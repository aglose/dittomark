package com.adv

import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.Saver
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.mapSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.autoSaver

class Shadow {
    fun <T> listSaver(save: (T) -> List<Any>, restore: (List<Any>) -> T): Any = Unit

    @Composable
    fun Use() {
        val a = rememberSaveable(listSaver<Int>({ listOf(it) }, { it[0] as Int })) { 1 }
    }
}

class Shadow2 {
    @Composable
    fun <T : Any> rememberSaveable(vararg inputs: Any?, init: () -> T): T = init()

    @Composable
    fun Use() {
        val a = rememberSaveable(autoSaver<Int>()) { 1 }
    }
}

@Composable
fun Local() {
    fun autoSaver(): Any = 1
    val a = rememberSaveable(autoSaver()) { 1 }
}

@Composable
fun Forms(key: String) {
    val a = rememberSaveable(autoSaver<Int>(), key = key) { 1 }
    val b = rememberSaveable((autoSaver<Int>())) { 1 }
    val c = rememberSaveable(@Suppress("x") autoSaver<Int>()) { 1 }
    val d = rememberSaveable(androidx.compose.runtime.saveable.autoSaver<Int>()) { 1 }
    val e = rememberSaveable(autoSaver<Int>()) { mutableStateOf(1) }
    val f = rememberSaveable(inputs = arrayOf(autoSaver<Int>())) { 1 }
    val g = rememberSaveable(key, autoSaver<Int>()) { 1 }
    val h = rememberSaveable(Saver<Int, Int>(save = { it }, restore = { it })) { 1 }
    val i = rememberSaveable(mapSaver<Int>(save = { mapOf() }, restore = { 1 })) { 1 }
    val j = rememberSaveable(object : Saver<Int, Int> {
        override fun androidx.compose.runtime.saveable.SaverScope.save(value: Int) = value
        override fun restore(value: Int) = value
    }) { 1 }
    val k = rememberSaveable(autoSaver<Int>(), init = { 1 })
    val l = rememberSaveable(saver = autoSaver<Int>()) { 1 }
}
