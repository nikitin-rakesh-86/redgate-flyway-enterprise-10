<h1 align="center">Redgate Flyway Enterprise 10 - Database Migration Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-23a5d5?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>Redgate Flyway Enterprise 10 - database migration, schema versioning, deployment pipelines, SQL change automation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Redgate Flyway Enterprise 10 on Windows, reference page banner" width="100%"></p>

<h2 align="center">Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://nikitin-rakesh-86.github.io/redgate-flyway-enterprise-10/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* Flyway Enterprise is a database migration tool that versions schema changes like source code across teams.
* On day one, you point it at a database, generate a baseline, and author your first versioned migration.
* After you press Migrate, your schema is updated and a history table records exactly what ran.

## First 3 clicks

1. Click **File > New Project** and choose your database type (SQL Server, PostgreSQL, Oracle) from the dropdown.
2. Click **Connect** on the toolbar, enter your server and credentials, then press **Test Connection** and **Save**.
3. Click **Migrate** on the toolbar to apply pending migrations, or **Baseline** first if the schema already exists.

## Keyboard shortcuts
​
| Shortcut | Action |
| --- | --- |
| Ctrl+N | New migration script |
| Ctrl+S | Save current migration |
| Ctrl+Shift+M | Open Migrate dialog |
| Ctrl+B | Run Baseline |
| Ctrl+I | Open Info panel |
| Ctrl+H | Open migration history |
| Ctrl+T | Test database connection |
| F5 | Refresh schema snapshot |
| Ctrl+Shift+V | Validate pending migrations |
| Ctrl+, | Open Preferences |

## Next steps

* **Set up a second environment** - add a staging connection profile so you can dry-run migrations before production.
* **Wire into CI** - export the CLI invocation from the Migrate dialog and drop it into your build pipeline.
* **Try undo migrations** - enable undo scripts in Preferences to pair every versioned change with a rollback.

## FAQ

### How does Flyway track which migrations have already run?

Every applied version is written to a schema history table (default name `flyway_schema_history`) with a checksum, timestamp, and success flag. On each Migrate run, Flyway compares files against that table and skips anything already recorded.
​
### Can I use Flyway on a database that already has tables?

Yes. Run Baseline once to mark the existing schema at a starting version, then author migrations from that point forward. Flyway will not touch pre-existing objects unless a migration script says so.

### What happens if a migration fails halfway through?

Flyway stops on the failed version and marks it in the history table. Fix the script, run Repair to clear the failed entry, then Migrate again. On databases with transactional DDL, the failed migration rolls back automatically.

## Notes

Redgate Flyway Enterprise is a commercial product of Redgate Software Ltd. Flyway is a registered trademark of Redgate. Database names and other marks belong to their respective owners.

<!-- m:d65a1eb108 -->

