package com.example.appcompat

import android.annotation.SuppressLint
import android.app.Activity
import android.widget.Toolbar
import androidx.appcompat.app.AppCompatActivity

open class MyActivity : AppCompatActivity() {
    fun testImplicit(tb: Toolbar) {
        setActionBar(tb)
    }

    fun testExplicitThis(tb: Toolbar) {
        this.setActionBar(tb)
    }

    fun testSuper(tb: Toolbar) {
        super.setActionBar(tb)
    }

    fun testLambdaLabeledThis(tb: Toolbar) {
        "hello".let {
            this@MyActivity.setActionBar(tb)
        }
    }

    inner class Inner {
        fun callOuter(tb: Toolbar) {
            setActionBar(tb)
        }
    }

    @SuppressLint("UseSupportActionBar")
    fun suppressedLint(tb: Toolbar) {
        setActionBar(tb)
    }

    @Suppress("UseSupportActionBar")
    fun suppressedKt(tb: Toolbar) {
        setActionBar(tb)
    }
}

class SubActivity : MyActivity() {
    fun testSub(tb: Toolbar) {
        setActionBar(tb)
    }
}

class OverridingActivity : AppCompatActivity() {
    override fun setActionBar(toolbar: Toolbar?) {
        super.setActionBar(toolbar)
    }

    fun callOverridden(tb: Toolbar) {
        setActionBar(tb)
    }
}

class CustomOverloadActivity : AppCompatActivity() {
    fun setActionBar(name: String) {}
    fun callCustom() {
        setActionBar("hello")
    }
}

class PlainActivity : Activity() {
    fun testPlain(tb: Toolbar) {
        setActionBar(tb)
        this.setActionBar(tb)
    }
}

fun helperDirect(a: AppCompatActivity, tb: Toolbar) {
    a.setActionBar(tb)
}

fun helperSub(a: MyActivity, tb: Toolbar) {
    a.setActionBar(tb)
}

fun helperNullable(a: AppCompatActivity?, tb: Toolbar) {
    a?.setActionBar(tb)
}

fun helperPlain(a: Activity, tb: Toolbar) {
    a.setActionBar(tb)
}

fun helperSmartCast(a: Activity, tb: Toolbar) {
    if (a is AppCompatActivity) {
        a.setActionBar(tb)
    }
}

fun AppCompatActivity.extHelper(tb: Toolbar) {
    setActionBar(tb)
}

fun scopeHelpers(a: AppCompatActivity, tb: Toolbar) {
    with(a) {
        setActionBar(tb)
    }
    a.apply {
        setActionBar(tb)
    }
}

fun helperSmartCastAny(a: Any, tb: Toolbar) {
    if (a is AppCompatActivity) {
        a.setActionBar(tb)
    }
}

fun helperExplicitCast(a: Activity, tb: Toolbar) {
    (a as AppCompatActivity).setActionBar(tb)
}

fun anonActivity(tb: Toolbar) {
    val obj = object : AppCompatActivity() {
        fun setup() {
            setActionBar(tb)
        }
    }
    obj.setActionBar(tb)

    val typed: AppCompatActivity = object : AppCompatActivity() {
        fun setup() {
            setActionBar(tb)
        }
    }
    typed.setActionBar(tb)

    class LocalAct : AppCompatActivity() {
        fun setup() {
            setActionBar(tb)
        }
    }
    LocalAct().setActionBar(tb)
}
