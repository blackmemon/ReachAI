# 0009 Sequence timer and due queue

Status: accepted

The server runs a timer once a minute. It reads `sequence_queue`, a small table with only an enrollment id, a company id and the next time. It has no row level security because it holds no personal data and the timer has to look across companies. Every send then runs inside that company's own transaction, so the normal company isolation applies. An enrollment that fails (for example no email provider) stops with the reason shown to the user instead of being retried blindly.
