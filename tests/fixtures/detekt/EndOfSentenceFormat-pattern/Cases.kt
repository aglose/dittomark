package cases

/** Ends with a semicolon; */
fun semicolon() {}

/** Ends with an exclamation mark! */
fun exclamation() {}

/** First. Second */
fun dotSpace() {}

/** TODO something */
fun todo() {}

/** Ends with a colon: */
fun colon() {}

/**
 * Line one
 * line two;
 */
fun endOfLastLine() {}

/**
 * Line one;
 * line two
 */
fun endOfFirstLine() {}

/**
 * Line one.
 * line two
 */
fun dotNewline() {}

/** See https://example.com */
fun url() {}

/** <p>html</p> */
fun html() {}

/**
 * Text
 *
 * @param a ends here.
 */
fun tagAfter(a: Int) {}
