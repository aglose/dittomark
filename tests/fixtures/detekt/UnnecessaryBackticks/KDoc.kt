package kdoc

/** [`single`] */
val a1 = 1

/** [`before`]*/
val a2 = 1

/**
 * Links: [`one`], [`two`.three], [four.`five`], [`six`.`seven`], [`eight nine`], [`is`], [plain].
 * Not links: [`a`](url) [`b`][ref] [text][`c`] ([`d`]) [`e`]: [`f`]
 * Odd: [`g`.] [`h`..`i`] [.`j`] [`k``l`] [`m`.n.`o p`.`q`] [] [``] [`r`
 * continued] [ `s`] [`t` ] [`u`,`v`]
 */
val a3 = 1

/**
 * Code spans: `code [`x1`] code` and ``double [`x2`] double`` and [`x3`] after.
 * Unbalanced ` span [`x4`]
 * next line [`x5`] and [`x6`]
 * again [`x7`].
 */
val a4 = 1

/**
 * Fenced:
 * ```
 * [`y1`]
 * ```
 * After fence [`y2`].
 * ```kotlin
 * val z = [`y3`]
 * ````
 * [`y4`] still inside because the fence lengths differ
 * ```
 * [`y5`] outside again
 * ~~~
 * [`y6`]
 * ~~~
 * [`y7`]
 * ``` not a fence ``` [`y8`]
 * [`y9`]
 */
val a5 = 1

/**
 *     [`i1`] indented at the start is code
 * paragraph
 *     [`i2`] continuation of a paragraph is not
 *
 *     [`i3`] after a blank line it is
 * back
 * 	[`i4`] tab in paragraph
 *
 * 	[`i5`] tab after blank
 *   [`i6`] two spaces
 */
val a6 = 1

/**
 * @param `p1` text [`p2`]
 * @param [`p3`] text
 * @see `s1`.`s2`
 * @see [`s3`]
 * @return `r1` and [`r2`]
 * @return [`r3`] and `r4` [`r5`]
 * @throws `t1` when [`t2`]
 * @exception `e1`
 * @sample `m1`.sample
 * @property `q1` desc
 * @author `u1` [`u2`]
 * @unknown `k1` [`k2`]
 * @constructor [`c1`]
 * @PARAM `P1`
 * @since [`n1`]
 * @receiver `v1`
 * @suppress `w1`
 * text @param `x1` not a tag
 * @param
 * `z1` on the next line
 * @param	`z2`
 * @param  `z3`.  trailing
 * @param `z 4` spaced
 * @param1 `z5`
 * @see`z6`
 * @param[`z7`]
 */
val a7 = 1

/**
 * Escapes \[`o1`] and \\[`o2`] and \`[`o3`]\` and [`o4`]\.
 */
val a8 = 1

/**
[`l1`] at the very beginning of a line
   [`l2`] after spaces
 * [`l3`]
 ** [`l4`]
 * * [`l5`]
 */
val a9 = 1

/** Nested /* [`n1`] */ comment [`n2`] */
val b1 = 1

/* [`notKdoc`] */
val b2 = 1

/**/
val b3 = 1

/**[`tight`]*/
val b4 = 1

/**
 * [`sup1`]
 */
@Suppress("UnnecessaryBackticks")
val b5 = 1

class Holder {
    /** [`member`] */
    @Suppress("UnnecessaryBackticks")
    fun suppressed() = 1

    /** [`member2`] */
    fun notSuppressed() {
        /** [`dangling1`] */
        @Suppress("UnnecessaryBackticks")
        println("x")
        /** [`dangling2`] */
    }

    @Suppress("UnnecessaryBackticks")
    fun suppressedBody() {
        /** [`dangling3`] */
        println("x")
        /** [`dangling4`] */
    }

    /** [`dangling5`] */
}

@Suppress("UnnecessaryBackticks")
class SuppressedHolder {
    /** [`member3`] */
    val x = 1
    /** [`dangling6`] */
}

/**
 * ```
 * [`unclosed1`]
 */
val b6 = 1

/**
 * `
 * [`unclosed2`]
 * no asterisk here means bad characters ` until
 next [`unclosed3`]
 * and then [`unclosed4`]
 */
val b7 = 1

/** [`end`] */
