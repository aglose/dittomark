package fixtures.stringliteralduplication.adversarial.crlf

// This file has CRLF line endings. A line break in a raw string is one character.
val four = """ab
c"""
val five = """ab
cd"""
val six = """a



b"""
val plain = "plain string"
    val indented = "indented string"
