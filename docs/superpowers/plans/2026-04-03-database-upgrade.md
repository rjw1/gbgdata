# GBG Data Explorer: Database Upgrade Plan (PostgreSQL 17 & Nominatim 5.2)

Date: 2026-04-03
Status: Proposed

## 1. Overview
This plan outlines the upgrade of the core database from PostgreSQL 15 to **PostgreSQL 17** (with PostGIS 3.5) and the geocoding service from Nominatim 4.4 to **Nominatim 5.2**.

## 2. PostgreSQL Support Lifecycle
Upgrading to PostgreSQL 17 ensures long-term support and access to the latest performance improvements.

| Version | Release Date | End of Life (EOL) | Status |
| :--- | :--- | :--- | :--- |
| **PostgreSQL 15** | Oct 13, 2022 | **Nov 11, 2027** | Supported (Current) |
| **PostgreSQL 17** | Sep 26, 2024 | **Nov 8, 2029** | **Target Stable** |

## 3. Proposed Version Changes
- **Core Database**: `postgis/postgis:15-3.3` $\rightarrow$ `postgis/postgis:17-3.5`
- **Backup Service**: `prodrigestivill/postgres-backup-local:15` $\rightarrow$ `prodrigestivill/postgres-backup-local:17`
- **Nominatim**: `mediagis/nominatim:4.4` $\rightarrow$ `mediagis/nominatim:5.2` (Uses PG 14 internally)

## 4. Affected Files
- `docker-compose.yml`
- `docker-compose.prod.yml`
- `docker-compose.test.yml`
- `docker-compose.nominatim.yml`
- `docs/adr/0002-technology-stack.md`
- `Makefile` (Verification of `pg_isready` on new version)

## 5. Execution Workflow (Safe Path)

### Phase 1: Preparation & Backup
1. **Backup Data**: Export all existing data from the current PostgreSQL 15 container.
   ```bash
   docker exec -t gbgdata-db-1 pg_dumpall -c -U user > full_backup.sql
   ```
2. **Stop and Clean**: Remove existing containers and **volumes** (PG 17 cannot read PG 15 data files).
   ```bash
   docker compose down -v
   ```

### Phase 2: Configuration Update
1. Update all `docker-compose*.yml` files with the new image tags.
2. Update `docs/adr/0002-technology-stack.md` to reflect the new baseline.

### Phase 3: Deployment & Restore
1. **Launch Database**: Start the new PostgreSQL 17 container.
   ```bash
   docker compose up -d db
   ```
2. **Restore Data**: Import the SQL dump into the new instance.
   ```bash
   cat full_backup.sql | docker exec -i gbgdata-db-1 psql -U user
   ```
3. **Nominatim Re-import**: If using Nominatim, perform a fresh import of the `.osm.pbf` file as schema changes between 4.4 and 5.2 may be incompatible.

### Phase 4: Validation
1. Run `make sqlx-prepare` to update the offline query cache for PostgreSQL 17 metadata.
2. Execute the full test suite (`make test`) and E2E tests (`make e2e`).

## 6. Critical Caveats & Risks
- **Volume Incompatibility**: **BREAKING CHANGE.** PostgreSQL will fail to start if the existing `db-data` volume is not cleared before upgrading the image.
- **SQLx Metadata**: Query verification may fail if `sqlx-prepare` is not run against the new database version.
- **Nominatim Storage**: Ensure the host has enough disk space for a potentially larger Nominatim 5.2 index.
- **WASM Compatibility**: Verify that spatial query results in the frontend remain consistent with PostGIS 3.5.
