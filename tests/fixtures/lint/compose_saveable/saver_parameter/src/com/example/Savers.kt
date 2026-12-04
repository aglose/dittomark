package com.example

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.Saver
import androidx.compose.runtime.saveable.SaverScope
import androidx.compose.runtime.saveable.autoSaver
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.mapSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue

@Composable
fun Saves(key: String) {
    val a = rememberSaveable(listSaver<Int, Int>({ listOf(it) }, { it[0] })) { 1 }
    val b = rememberSaveable(mapSaver(save = { mapOf("a" to it) }, restore = { it["a"] as Int })) { 1 }
    val c = rememberSaveable(Saver<Int, Int>({ it }, { it })) { 1 }
    val d = rememberSaveable(autoSaver<Int>()) { 1 }
    val e = rememberSaveable(saver = listSaver<Int, Int>({ listOf(it) }, { it[0] })) { 1 }
    val f = rememberSaveable(key, listSaver<Int, Int>({ listOf(it) }, { it[0] })) { 1 }
    val g = rememberSaveable(
        object : Saver<Int, Int> {
            override fun SaverScope.save(value: Int): Int = value
            override fun restore(value: Int): Int = value
        }
    ) { 1 }
    val h = rememberSaveable(androidx.compose.runtime.saveable.listSaver<Int, Int>({ listOf(it) }, { it[0] })) { 1 }
    val i = rememberSaveable(key) { 1 }
    var j by rememberSaveable(listSaver<MutableState<Int>, Int>({ listOf(it.value) }, { mutableStateOf(it[0]) })) { mutableStateOf(1) }
    val k = rememberSaveable((autoSaver<Int>())) { 1 }
    val l = rememberSaveable(autoSaver<Int>(), init = { 1 })
    val m = rememberSaveable(autoSaver<Int>(), key = "k") { 1 }
    val n = rememberSaveable(autoSaver<Int>(), autoSaver<Int>()) { 1 }
    val o = rememberSaveable(*arrayOf<Any>(key)) { 1 }
    val p = rememberSaveable(inputs = arrayOf<Any>(autoSaver<Int>())) { 1 }
    val q = androidx.compose.runtime.saveable.rememberSaveable(autoSaver<Int>()) { 1 }
    val r = rememberSaveable(autoSaver<Int>(), key) { 1 }
    val s = rememberSaveable(object : Any() {}) { 1 }
}
