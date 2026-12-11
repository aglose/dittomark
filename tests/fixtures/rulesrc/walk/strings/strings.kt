// Raw strings: an entry per line and per line break, per backslash and per lone quote.
val a = """
    line \S*
    "quoted" ""
"""
val b = "$x${y}z\n"
val c = $$"$x $$y"
