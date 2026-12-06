package test.pkg

import android.annotation.SuppressLint
import android.content.Context
import android.content.SharedPreferences

class CustomPrefs {
    fun getStringSet(key: String, defValues: Set<String>?): MutableSet<String> = HashSet()
}

class SharedPrefsCases {
    fun directChained(prefs: SharedPreferences) {
        prefs.getStringSet("k", null)?.add("v")
        prefs.getStringSet("k", emptySet())!!.remove("v")
        prefs.getStringSet("k", null)?.addAll(listOf("a"))
        prefs.getStringSet("k", null)?.removeAll(listOf("a"))
        prefs.getStringSet("k", null)?.retainAll(listOf("a"))
        prefs.getStringSet("k", null)?.clear()
    }

    fun viaLocalVar(prefs: SharedPreferences) {
        val set = prefs.getStringSet("k", null)
        set?.add("v")
        set?.remove("v")
        set?.clear()
        val alias = set
        alias?.add("v2")
    }

    fun viaScopeFunctions(prefs: SharedPreferences) {
        prefs.getStringSet("k", null)?.apply {
            add("a")
        }
        prefs.getStringSet("k", null)?.also {
            it.remove("b")
        }
        prefs.getStringSet("k", null)?.let { s ->
            s.clear()
        }
        prefs.getStringSet("k", null)?.run {
            retainAll(emptyList())
        }
        val set = prefs.getStringSet("k", null)
        if (set != null) {
            with(set) {
                add("c")
            }
        }
    }

    fun viaContextCall(ctx: Context) {
        val prefs = ctx.getSharedPreferences("my_prefs", Context.MODE_PRIVATE)
        val set = prefs.getStringSet("k", null)
        set?.add("x")
    }

    fun viaElvisAndCast(prefs: SharedPreferences) {
        val set = prefs.getStringSet("k", null) ?: mutableSetOf()
        set.add("x")
        val castSet = prefs.getStringSet("k", null) as? MutableSet<String>
        castSet?.add("y")
    }

    fun viaReassign(prefs: SharedPreferences) {
        var set = prefs.getStringSet("k", null)
        set = HashSet()
        set.add("safe?")
    }

    fun safeCopiesAndReads(prefs: SharedPreferences, custom: CustomPrefs) {
        val copy = HashSet(prefs.getStringSet("k", emptySet()))
        copy.add("ok")
        val mutableCopy = prefs.getStringSet("k", null)?.toMutableSet()
        mutableCopy?.add("ok")
        val s = prefs.getStringSet("k", null)
        s?.contains("x")
        s?.isEmpty()
        custom.getStringSet("k", null).add("not_shared_prefs")
    }

    @SuppressLint("MutatingSharedPrefs")
    fun suppressed(prefs: SharedPreferences) {
        prefs.getStringSet("k", null)?.add("v")
    }
}

class InitHost(prefs: SharedPreferences) {
    init {
        prefs.getStringSet("k", null)?.add("in_init")
    }
}
