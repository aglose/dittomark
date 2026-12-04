package io.element.android.cases

import androidx.datastore.preferences.preferencesDataStore
import kotlin.runCatching as rc

class Repo(private val api: Api) {
    fun a() = runCatching { api.load() }
    fun b() = runCatching<Int> { 1 }
    fun c() = api.result().mapCatching { it + 1 }
    fun d() = kotlin.runCatching { 2 }
    fun e() = rc { 3 }
    fun f() = runCatchingExceptions { 4 }
    fun g() = tryOrNull { 5 }
    fun h() {
        val r = runCatching(::helper)
        listOf(1).map { runCatching { it } }
        val x = `runCatching` { 6 }
    }
    fun runCatching() = Unit
    fun i() = this.runCatching()
    fun mapCatchingExceptions() = Unit
}

private val Context.store by preferencesDataStore(name = "settings")
private val Context.other by lazy { preferencesDataStore(name = "x") }
val Context.third
    by preferencesDataStore("third")
class Holder {
    val prefs by   preferencesDataStore(name = "y")
}
