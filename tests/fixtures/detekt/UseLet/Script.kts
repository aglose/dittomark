val x: Int? = null
if (x == null) null else x
val y = if (x != null) x else null
fun f() = if (null == x) null else x
