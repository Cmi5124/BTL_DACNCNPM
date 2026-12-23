-- Only installed by the consumer demo launcher. No roles are granted by Google.
CREATE TABLE IF NOT EXISTS web_identities (
    user_id uuid PRIMARY KEY REFERENCES users(id),
    gmail text NOT NULL UNIQUE,
    google_sub text NOT NULL UNIQUE,
    password_hash text,
    password_changed_at timestamptz,
    setup_session text,
    setup_until timestamptz
);
REVOKE ALL ON web_identities FROM PUBLIC;
GRANT SELECT, INSERT, UPDATE (setup_session, setup_until, password_hash, password_changed_at)
    ON web_identities TO ai_ims_runtime;

-- Keep earlier demo data in place, inaccessible to the web service.
DO $retire$
DECLARE
    legacy_table text;
BEGIN
    FOREACH legacy_table IN ARRAY ARRAY['customers','customer_sessions','customer_orders','customer_order_items']
    LOOP
        IF to_regclass('public.' || legacy_table) IS NOT NULL THEN
            EXECUTE format('REVOKE ALL PRIVILEGES ON TABLE public.%I FROM ai_ims_runtime, PUBLIC', legacy_table);
        END IF;
    END LOOP;
END
$retire$;
