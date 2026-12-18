"""PF13 regression tests. No Docker, production credentials or external network."""
import importlib.util
import json
import threading
import unittest
from http.client import HTTPConnection
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from unittest.mock import patch
from urllib.error import HTTPError, URLError


source = Path(__file__).resolve().parents[1] / 'infrastructure/scripts/consumer-qa.py'
spec = importlib.util.spec_from_file_location('consumer_qa', source)
qa = importlib.util.module_from_spec(spec)
spec.loader.exec_module(qa)

PLAN = {'days': 1, 'warehouse_id': 'WH001'}
REFERENCE = dict(warehouse_id='WH001', sku='SP001', opening=0, bins=[],
                 scenario={'timeline': [{'closing': 0}]})


class SimulationHandler(BaseHTTPRequestHandler):
    protocol_version = 'HTTP/1.1'

    def log_message(self, *args):
        pass

    def handle(self):
        try:
            super().handle()
        except (ConnectionResetError, ConnectionAbortedError, BrokenPipeError):
            # The failure tests intentionally close a socket before consuming its body.
            if not self.server.expect_disconnect:
                raise

    def do_POST(self):
        plan = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
        self.server.hits.append((self.client_address, self.path, plan))
        body = self.server.body
        self.send_response(self.server.status)
        self.send_header('Content-Length', str(len(body)))
        self.end_headers()
        self.wfile.write(body)


class TransportTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.server = ThreadingHTTPServer(('127.0.0.1', 0), SimulationHandler)
        cls.worker = threading.Thread(target=cls.server.serve_forever, daemon=True)
        cls.worker.start()

    @classmethod
    def tearDownClass(cls):
        cls.server.shutdown()
        cls.server.server_close()
        cls.worker.join(timeout=2)

    def setUp(self):
        self.server.hits = []
        self.server.status = 200
        self.server.expect_disconnect = False
        self.server.body = json.dumps(dict(REFERENCE, as_of='ignored')).encode()
        self.port = self.server.server_port
        self.client = qa.SimulationClient(self.port, True)
        self.addCleanup(self.client.close)

    def measure(self, client=None):
        return (client or self.client).measure('test-only', PLAN, REFERENCE)

    def test_reuse_and_control_send_every_request(self):
        for keep in (True, False):
            with self.subTest(keep=keep):
                self.server.hits.clear()
                client = qa.SimulationClient(self.port, keep)
                self.addCleanup(client.close)
                rows = [self.measure(client) for _ in range(3)]
                self.assertEqual([r['reused'] for r in rows], [False, keep, keep])
                self.assertEqual([r['result'] for r in rows], ['ok'] * 3)
                self.assertEqual(len(self.server.hits), 3)
                self.assertEqual(len({h[0] for h in self.server.hits}), 1 if keep else 3)
                for _, path, plan in self.server.hits:
                    self.assertEqual(path, '/api/v1/storage/simulate')
                    self.assertEqual(plan, PLAN)

    def test_original_label_loses_the_failure_phase(self):
        # Two distinct faults produce the same old label. Neither proves what
        # happened to a particular historical sample.
        with patch.dict(qa.SERVER, {'test': 'http://127.0.0.1:'+str(self.port)}):
            for operation in ('connect', 'send'):
                with self.subTest(operation=operation), patch.object(
                        HTTPConnection, operation, side_effect=TimeoutError('test-only')):
                    with self.assertRaises(URLError) as failure:
                        qa.api('test', 'storage/simulate', PLAN)
                    exc = failure.exception
                    self.assertEqual(type(exc).__name__+'-'+str(getattr(exc, 'code', '')), 'URLError-')
                    self.assertEqual(qa.error_label(exc), 'TimeoutError')

    def test_fault_is_counted_once_and_next_sample_can_reconnect(self):
        self.server.expect_disconnect = True
        for method, phase in [('connect', 'connect'), ('request', 'send'), ('getresponse', 'headers')]:
            self.client.close()
            with self.subTest(phase=phase), patch.object(
                    self.client.http, method, side_effect=TimeoutError('test-only')) as call:
                row = self.measure()
                self.assertEqual(row['phase'], phase)
                self.assertEqual(row['result'], 'TimeoutError')
                self.assertNotIn('test-only', json.dumps(row))
                call.assert_called_once()
                self.assertIsNone(self.client.http.sock)
            self.assertEqual(self.measure()['result'], 'ok')

    def test_reused_connection_failure_no_automatic_replay(self):
        self.measure()
        with patch.object(self.client.http, 'request', side_effect=BrokenPipeError()) as call:
            failed = self.measure()
            self.assertTrue(failed['reused'])
            self.assertEqual(failed['phase'], 'send')
            self.assertEqual(failed['result'], 'BrokenPipeError')
            call.assert_called_once()
        self.assertFalse(self.measure()['reused'])
        self.assertEqual(len(self.server.hits), 2)

    def test_http_denial_and_service_outage_are_failures(self):
        self.server.expect_disconnect = True
        for status in (401, 403, 503):
            with self.subTest(status=status):
                self.server.status = status
                row = self.measure()
                self.assertEqual(row['status'], status)
                self.assertEqual(row['phase'], 'headers')
                self.assertNotEqual(row['result'], 'ok')
                with HTTPError('local', status, 'hidden', {}, None) as error:
                    self.assertEqual(qa.error_label(error), 'HTTPError-'+str(status))
        self.assertEqual(len(self.server.hits), 3)

    def test_bad_body_and_inconsistent_stock_fail_closed(self):
        for body, phase in [(b'invalid', 'body'),
                            (json.dumps(dict(REFERENCE, as_of='t', opening=1)).encode(), 'compare'),
                            (json.dumps(dict(REFERENCE, as_of='t', sku='SP002')).encode(), 'compare'),
                            (json.dumps(dict(REFERENCE, as_of='t', extra=1)).encode(), 'compare')]:
            self.server.body = body
            self.assertEqual(self.measure()['phase'], phase)
            self.assertIsNone(self.client.http.sock)

    def test_boundary_and_test_namespace(self):
        self.assertIsNone(qa.quantile([], .95))
        self.assertEqual(qa.quantile([2], .95), 2)
        self.assertEqual(qa.quantile(list(range(1, 21)), .95), 19)
        with patch.object(qa, 'docker') as docker:
            with self.assertRaises(RuntimeError):
                qa.stop(qa.SOURCE)
            with self.assertRaises(RuntimeError):
                qa.sql(qa.SOURCE, 'UPDATE inventory')
            docker.assert_not_called()


if __name__ == '__main__':
    unittest.main()
