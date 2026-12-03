# 0005 Generic records table

Status: accepted

Pages share one table with JSONB data, driven by the column tables in shared. Reason: 23 pages with the same behaviour, one place for search, import, export and permissions. Trade-off: no foreign keys between records and weaker type checks in the database; checks are done in backend.
