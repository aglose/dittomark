package crlf

val foo = 1
val raw1 = """$`foo`bar
rest"""
val raw2 = """$`foo`bar"""
val raw3 = """$`foo`
bar"""
val plain = "$`foo`bar"

/**
 * [`c1`] paragraph
 *     [`c2`] four spaces after a paragraph line: with CRLF two line breaks were counted
 * ```
 * [`c3`]
 * ```
 * [`c4`] the fence above cannot close: its line ends in a carriage return
 */
val `documented` = 1

/**
 * `span
 * [`c5`]
 * end` [`c6`]
 */
val x = 1

/**
 * @param `c7` text
 * @see [`c8`]
 */
val y = 1
