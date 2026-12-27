-- sdkwork:migration
-- id: 0002_browser_reference_indexes
-- engine: postgres
-- module: browser
-- purpose: Add leading supporting indexes for reference/foreign-key columns
--   and tenant-leading indexes for tenant-scoped tables without one
--   (DATABASE_SPEC.md sections 10.1 and 10.2, DB180).
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (concurrent builds; does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min
--
-- Run each statement outside a transaction (CREATE INDEX CONCURRENTLY is
-- rejected inside one). An interrupted build may leave an invalid index; drop
-- that exact invalid index and rerun.

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_browser_session_tenant_scope
    ON browser_session (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_browser_bookmark_tenant_scope
    ON browser_bookmark (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_browser_history_tenant_scope
    ON browser_history (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_browser_tab_tenant_scope
    ON browser_tab (tenant_id, id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_browser_download_tenant_scope
    ON browser_download (tenant_id, id);
