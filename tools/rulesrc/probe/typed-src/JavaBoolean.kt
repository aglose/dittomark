// java.lang.Boolean written as a type: not the same class as kotlin.Boolean.
package typedprobe

val jb: java.lang.Boolean? = null
val jbNonNull: java.lang.Boolean = java.lang.Boolean.TRUE as java.lang.Boolean
val jbString: java.lang.String? = null

fun javaBooleanParam(flag: java.lang.Boolean?, other: java.lang.Boolean) {}

typealias JavaFlag = java.lang.Boolean

val jbAlias: JavaFlag? = null
