package test.pkg

import androidx.compose.runtime.*

fun doSomething() {}
fun nullableUnit(): Unit? = null
fun <T> make(): T = TODO()
val lambdaUnit: () -> Unit = {}


class Box<T>(val value: T)

@Composable
fun Unit.Self() {
    remember(this) { 1 }
    remember(this@Self) { 1 }
}

@Composable
fun Edges(c: Boolean, n: Int, box: Box<Unit>) {
    remember(TODO()) { 1 }
}

@Composable
fun Edges2(c: Boolean, n: Int, box: Box<Unit>) {
    remember(error("x")) { 1 }
}

@Composable
fun Edges3(c: Boolean, n: Int, box: Box<Unit>, arr: Array<Any?>) {
    remember(n.let { }) { 1 }
    remember(if (c) 1 else doSomething()) { 1 }
    remember(when (n) { 1 -> doSomething(); else -> Unit }) { 1 }
    remember(try { doSomething() } catch (e: Exception) { }) { 1 }
    remember(doSomething() ?: 1) { 1 }
    remember(nullableUnit() ?: Unit) { 1 }
    remember(nullableUnit()!!) { 1 }
    remember(key1 = doSomething(), calculation = { 1 })
    remember(calculation = { 1 })
    remember(remember(doSomething()) { Unit }) { 1 }
    remember(box.value) { 1 }
    remember(make<Unit>()) { 1 }
    remember(lambdaUnit()) { 1 }
    remember(lambdaUnit.invoke()) { 1 }
    remember(*arr, doSomething()) { 1 }
    LaunchedEffect(key1 = Unit.also { }) {}
    LaunchedEffect(keys = arrayOf(doSomething())) {}
    key(doSomething(), doSomething()) {}
    key(keys = arrayOf(doSomething())) {}
    val a = listOf(1).map { remember(doSomething()) { it } }
    val b = run { remember(doSomething()) { 1 } }
    val d = if (c) remember(doSomething()) { 1 } else 0
    val e = remember(doSomething()) { 1 }.let { it + 1 }
    println(a.size + b + d + e)
    remember(c.also { }) { 1 }
    remember(n.toString().also { }) { 1 }
    remember(Unit.toString()) { 1 }
    remember(Unit.hashCode()) { 1 }
    remember(@Suppress("UNUSED") doSomething()) { 1 }
    remember(label@ doSomething()) { 1 }
    remember(Unit::class) { 1 }
    remember(object : Any() {}.hashCode()) { 1 }
}
