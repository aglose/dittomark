package unnecnotnull

fun cases(nonNull: String, nullable: String?, anyVal: Any) {
    requireNotNull(nonNull)
    checkNotNull(nonNull)
    checkNotNull(nonNull) { "msg" }
    requireNotNull(value = nonNull)
    kotlin.requireNotNull(nonNull)
    requireNotNull(nullable)
    checkNotNull(nullable)
    if (nullable != null) {
        requireNotNull(nullable)
    }
    val j = System.getProperty("k")
    requireNotNull(j)
    val casted = anyVal as String
    checkNotNull(casted)
}

class CustomCheck {
    fun requireNotNull(x: Any?) = x
    fun call(s: String) {
        requireNotNull(s)
    }
}
