@file:Suppress("Unused")
package nt	// pkg trailing
import a.b	// import trailing
import c.d	

/**	
 * @param	x	doc
 */
@Suppress("NoTabs")
class S
	
@Suppress("NoTabs") typealias TA = Int	// ta
@Suppress("NoTabs") object O	// o
fun f() {
    when (	val x = 1) {
        1	-> {}
        else -> {}
    }
    for (	i in 0..1) {}
    try {} catch (	e: Exception) {}
    val o = object {	}
    if (true) {}	else {}
}	