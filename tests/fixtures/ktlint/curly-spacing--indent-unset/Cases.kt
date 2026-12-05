class A{
    fun f(){}
    fun g() {}
    fun h()
    {
    }
    init
    {
    }
    val a = listOf(1).map{it}
    val b = listOf(1).map {it }
    val c = listOf(1).map { it}
    val d = listOf(1).map { it }.filter { true }
    val e = listOf(1).map { it } .filter { true }
    val f = listOf(1).map( { it })
    val g = listOf(1).map({ it })
    val h = run@{ 1 }
    val i = run@ { 1 }
    val j = listOf({ 1 }, { 2 })
    val k = arrayOf({ 1 } , { 2 })
    val l = run { 1 }!!
    val m = run { 1 } !!
    val n = run { listOf(1) }[0]
    val o = run { listOf(1) } [0]
    val p = run { "s" }?.length
    val q = run { 1 }..run { 2 }
    val r = "${run{1}}"
    val s = "{a}"
    val t = run { 1 }; val u = 2
    val v = run { }
    val w = run {}
    val x = run { 1 }// c
    val y = run /* c */{ 1 }
    val z = run { 1 }::class
}

class B
{
}

object C{}

fun i(x: Int) {
    if (x > 0){
    } else{
    }
    if (x > 0)
    {
    }
    when (x)
    {
        1 ->{}
        else -> {}
    }
    try
    {
    } catch (e: Exception)
    {
    }
    val l = listOf(1).map
    { it }
    for (i in 0..x){}
    while (x > 0){}
}

enum class E { X{ }, Y }

interface I {}
