package com.example

import android.app.Activity as Screen
import com.example.other.OtherBase
import com.example.other.Marker
import android.os.Bundle

class Outer : Screen() {
    val main = R.layout.outer

    class Inner : Screen() {
        val l = R.layout.inner
    }
}

class Aliased : Screen() {
    val l = R.layout.aliased
}

class FromOther : OtherBase() {
    val l = R.layout.from_other
}

class Secondary : Screen {
    constructor() : super()
    val l = R.layout.secondary
}

class WithInterface : Marker, Runnable {
    override fun run() {
        val l = R.layout.with_interface
    }
}

class Qualified : android.app.Activity() {
    val l = R.layout.qualified
}

object ViaObject : Screen() {
    val l = R.layout.via_object
}

fun helper(a: Screen) {
    class Local : Screen() {
        init {
            setTheme(R.style.Blank)
        }
        val l = R.layout.local_class
    }
    val o = object : Screen() {
        val l = R.layout.anonymous
    }
}
