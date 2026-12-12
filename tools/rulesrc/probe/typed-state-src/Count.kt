// The one property that is not Boolean is inferred from a JDK call.
package typedstate

val length = System.getenv("X").length
val written: Boolean = false
