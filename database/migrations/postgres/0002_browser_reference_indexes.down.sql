-- sdkwork:migration
-- id: 0002_browser_reference_indexes
-- engine: postgres
-- module: browser
-- purpose: Revert the reference/tenant supporting indexes.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_browser_session_tenant_scope;
DROP INDEX CONCURRENTLY IF EXISTS idx_browser_bookmark_tenant_scope;
DROP INDEX CONCURRENTLY IF EXISTS idx_browser_history_tenant_scope;
DROP INDEX CONCURRENTLY IF EXISTS idx_browser_tab_tenant_scope;
DROP INDEX CONCURRENTLY IF EXISTS idx_browser_download_tenant_scope;
