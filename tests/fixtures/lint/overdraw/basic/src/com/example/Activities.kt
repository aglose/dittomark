package com.example

import android.app.Activity
import android.app.ListActivity
import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup

class MainActivity : Activity()

class CodeActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.from_code)
        setContentView(com.example.R.layout.from_qualified)
        runOnUiThread { layoutInflater.inflate(R.layout.from_lambda, null) }
    }

    class Holder {
        val layout = R.layout.from_nested
    }

    companion object {
        const val LAYOUT = R.layout.from_companion
    }
}

class SetThemeActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        setTheme(R.style.BlankTheme)
        super.onCreate(savedInstanceState)
        setContentView(R.layout.from_set_theme)
    }
}

class SetThemeTwiceActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        setTheme(R.style.BlankTheme)
        this.setTheme(R.style.AppTheme)
        super.onCreate(savedInstanceState)
        setContentView(R.layout.from_set_theme_twice)
    }
}

/** Not an activity: its setTheme is nobody's theme. */
class ThemeHelper(private val activity: Activity) : Runnable {
    override fun run() {
        activity.setTheme(R.style.BlankTheme)
        activity.layoutInflater.inflate(R.layout.from_non_activity, null)
    }
}

/** A library superclass with no theme anywhere: whether it is an activity changes nothing. */
class LibActivity : ListActivity() {
    val layout = R.layout.from_lib
}

abstract class BaseActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        setTheme(R.style.TransparentTheme)
        super.onCreate(savedInstanceState)
        setContentView(R.layout.from_base)
    }
}

class DerivedActivity : BaseActivity()

/** The first activity of a layout that has a theme decides. */
class FirstActivity : Activity() {
    val layout = R.layout.from_two
}

class SecondActivity : Activity() {
    init {
        setTheme(R.style.BlankTheme)
    }
    val layout = R.layout.from_two
}
