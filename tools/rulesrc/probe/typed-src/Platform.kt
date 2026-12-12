// Types from Java: platform types are flexible, `Boolean!`.
package typedprobe

val platformGet = java.util.Optional.of(true).get()
val platformValueOf = java.lang.Boolean.valueOf("true")
val platformBoolean = java.lang.Boolean.TRUE
val platformString = System.getProperty("x")
val platformArg: Boolean = java.util.Optional.of(true).get()
