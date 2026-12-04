package fixtures.stringliteralduplication.adversarial.pairs.mixed

// One raw string below has a CRLF line break in it, the other an LF: the same string.
val a = """two
lines"""
val b = """two
lines"""
