package own.kdoc

import own.decl.Documented
import own.decl.FreeDocTarget
import own.decl.LinkTarget
import own.decl.LocalDocTarget
import own.decl.ParamDocTarget
import own.decl.PropDocTarget
import own.decl.SeeTarget
import own.decl.ThrowsTarget

/**
 * Uses [Documented].
 * @see own.decl.SeeTarget
 * @throws ThrowsTarget when
 */
fun kdoc() {
    /** About [FreeDocTarget] */
    println()
    /** About [LocalDocTarget] */
    val x = 1
    println(x)
}

/**
 * A [text][LinkTarget].
 * @property p the [PropDocTarget]
 */
class KDocClass(val p: Int)

/**
 * @param x the [ParamDocTarget]
 */
fun kdoc2(x: Int) = x
