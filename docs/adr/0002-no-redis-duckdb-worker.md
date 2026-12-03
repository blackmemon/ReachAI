# 0002 No Redis, no DuckDB, no Web Worker

Status: accepted

Sessions and rate limits are in PostgreSQL. There is no analytics service and no worker yet because no requirement needs them at this size. Add Redis when sessions or lock checks become a load problem. The skill allows leaving these out when a requirement does not need them.
