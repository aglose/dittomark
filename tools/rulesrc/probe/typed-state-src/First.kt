// The first Boolean property is inferred from a JDK call; the second is written.
package typedstate

val first = System.getenv("X").isEmpty()
val second: Boolean = true
