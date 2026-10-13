-- Client-generated IDs make queued/offline community reports safe to retry.
-- NULL is retained for older clients; PostgreSQL permits multiple NULLs.
ALTER TABLE reports ADD COLUMN IF NOT EXISTS client_report_id VARCHAR(80);
CREATE UNIQUE INDEX IF NOT EXISTS idx_reports_client_report_id
    ON reports (client_report_id);
