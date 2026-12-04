package com.adv

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember

typealias U = Unit
typealias I = Int
typealias Lambda = @Composable () -> Unit

@Composable
fun AliasUnit(): U {}

@Composable
fun aliasUnitLower(): U {}

@Composable
fun AliasInt(): I = 1

@Composable
fun AliasLambdaParam(text: String, body: Lambda, other: Int) {}

@Composable
fun aliased() {
    val d = mutableStateOf(0L).value
    val e = mutableStateOf(0).apply { value = 2 }
    val f = (mutableStateOf(1.5f))
    val g = mutableStateOf(value = 3)
    val h = mutableStateOf(policy = androidx.compose.runtime.structuralEqualityPolicy(), value = 3)
    val i = mutableStateOf(3, androidx.compose.runtime.structuralEqualityPolicy())
    val j = mutableStateOf(3, (androidx.compose.runtime.structuralEqualityPolicy()))
    val k = mutableStateOf(3, androidx.compose.runtime.neverEqualPolicy())
    val l = mutableStateOf(+3)
    val m = mutableStateOf(-(3))
    val n = mutableStateOf(- -3)
    val o = mutableStateOf('c')
    val p = mutableStateOf(1_000)
    val q = mutableStateOf(0b101)
    val r = mutableStateOf(1e3)
    val s = mutableStateOf(1.0E-3F)
    val t = mutableStateOf(.5)
    val u = mutableStateOf<Int>(value = 1)
    val v = mutableStateOf<Int?>(1)
    val w = mutableStateOf<kotlin.Int>(1)
    val x = mutableStateOf<Number>(1)
    val y = mutableStateOf(9223372036854775807)
    val z = mutableStateOf(9223372036854775808)
    val aa = mutableStateOf(-9223372036854775808)
    val bb = mutableStateOf(0xFFFFFFFFFFFFFFFF)
    mutableStateOf(1)
    val ee = remember { mutableStateOf(5) }
    val ff by remember { mutableStateOf(6) }
    val gg = remember(1) label@{ mutableStateOf(7) }
    val hh = remember { counter = 1; mutableStateOf(8) }
}

class Props {
    val a = mutableStateOf(1)
    var b by mutableStateOf(2L)
    fun e() = mutableStateOf(5)
    fun g() { mutableStateOf(7) }
    fun h(): Any { mutableStateOf(8); return 1 }
    init { mutableStateOf(9) }
    val i = object { val x = mutableStateOf(10) }
    companion object { val j = mutableStateOf(11) }
}

val top = mutableStateOf(1.0)
