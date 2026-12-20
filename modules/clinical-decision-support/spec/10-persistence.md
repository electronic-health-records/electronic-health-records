## 10. Persistence

There is no database. The one thing written is the feedback file, append-only: time received, service, card, outcome,
accepted suggestions, the reason's code, whether there was a comment, and the outcome time.

A database is needed for audit, for analytics and for more than one instance (PS-1). It is to follow
electronic-health-records: PostgreSQL, append-only tables, plain SQL migrations with no down files.
