package case04

import java.sql.Date

fun collisionWithImport(d: java.util.Date) {
    val i: case01.ignored.IgnoredClass? = null
    case01.ignored.IgnoredClass.f()
    val dc: case01.deep.sub.DeepClass? = null
    println(i)
    println(dc)
}
