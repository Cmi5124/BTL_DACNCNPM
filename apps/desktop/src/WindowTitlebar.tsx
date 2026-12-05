import { useEffect, useState } from 'react';
import { isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { Minus, Square, Copy, X } from 'lucide-react';

export default function WindowTitlebar() {
  const [maximized, setMaximized] = useState(false), [error, setError] = useState('');
  const native = isTauri();
  useEffect(() => {
    if (!native) return;
    const current = getCurrentWindow(); let active = true; let stop: (() => void) | undefined;
    const refresh = () => { current.isMaximized().then(value => { if (active) setMaximized(value); }).catch(() => { if (active) setError('Không đọc được trạng thái cửa sổ'); }); };
    document.documentElement.classList.add('native-window'); refresh();
    current.onResized(refresh).then(unlisten => { if (active) stop = unlisten; else unlisten(); }).catch(() => { if (active) setError('Không theo dõi được kích thước cửa sổ'); });
    return () => { active = false; stop?.(); document.documentElement.classList.remove('native-window'); };
  }, [native]);
  if (!native) return null;
  async function act(action: 'minimize' | 'toggleMaximize' | 'close') { try { setError(''); await getCurrentWindow()[action](); } catch { setError('Không thực hiện được thao tác cửa sổ'); } }
  return <header className="window-titlebar" aria-label="Thanh tiêu đề ứng dụng">
    <div className="window-drag" onMouseDown={event => { if (event.button !== 0) return; event.preventDefault(); if (event.detail === 2) void act('toggleMaximize'); else if (event.detail === 1) getCurrentWindow().startDragging().catch(() => setError('Không kéo được cửa sổ')); }}><svg viewBox="0 0 32 32" aria-hidden="true"><rect width="32" height="32" rx="7" fill="#132c25" /><path d="m6 11 10-5 10 5-10 5Z" fill="#b4d5a5"/><path d="m6 13 9 4.5V27l-9-5Z" fill="#75bca0"/><path d="m17 17.5 9-4.5v9l-9 5Z" fill="#438f72"/></svg><span>TechSupply <span className="window-title-separator">·</span> AI-IMS</span></div>
    {error && <span className="window-error" role="status">{error}</span>}
    <div className="window-buttons"><button aria-label="Thu nhỏ cửa sổ" onClick={() => act('minimize')}><Minus size={17}/></button><button aria-label={maximized ? 'Khôi phục cửa sổ' : 'Phóng to cửa sổ'} onClick={() => act('toggleMaximize')}>{maximized ? <Copy size={15}/> : <Square size={15}/>}</button><button className="window-close" aria-label="Đóng ứng dụng" onClick={() => act('close')}><X size={19}/></button></div>
  </header>;
}
