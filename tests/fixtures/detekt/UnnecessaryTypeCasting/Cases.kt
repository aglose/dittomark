package cases

fun reports(objList: List<Any>) {
    objList.any { it as? String != null }
    objList.any { null != it as? String }
}

fun typeChecking(objList: List<Any>) {
    objList.any { it is String }
}

fun usedCast(objList: List<Any>) {
    objList.any { it as? String != "foo" }
    objList.any { "foo" == it as? String }
}

fun stored(any: Any) {
    val castResult = any as? String
    print(castResult)
}

fun unsafeCast(objList: List<Any>) {
    objList.any { it as String != null }
}

fun shapes(any: Any?, other: Any?) {
    val a = any as? String == null
    val b = null == any as? String
    val c = any as? String !== null
    val d = any as? String === null
    val e = (any as? String) != null
    val f = null != (any as? String)
    val g = any as? String != (null)
    val h = any as? String != other
    val i = any as? String != other as? String
    val j = any as? List<String> != null
    val k = any as? kotlin.collections.Map<String, Int>? != null
    val l = any as?
        String != null
    val m = any
        as? String != null
    val n = any as? String
        ?: other as? String != null
    val o = (any ?: other) as? String != null
    val p = any as? String as? CharSequence != null
    val q = any as? String != null && other as? Int != null
    val r = !(any as? String != null)
    val s = if (any as? String != null) 1 else 2
    val t = any as? String != null == true
    val u = any?.let { it as? String } != null
    val v = any as?String != null
    val w = any as ? String != null
    val x = null != null
    val y = any as? String? != null
    val z = any as? (String) != null
    while (any as? Int != null) {
    }
    require(any as? Int != null) { "x" }
}

@Suppress("UnnecessaryTypeCasting")
fun suppressed(any: Any?) = any as? String != null
