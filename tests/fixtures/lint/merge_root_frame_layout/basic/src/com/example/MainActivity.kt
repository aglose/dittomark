package com.example

import android.app.Activity
import android.app.Dialog
import android.os.Bundle
import android.view.LayoutInflater
import android.view.ViewGroup

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.content)
        this.setContentView(R.layout.from_kotlin_this)
        setContentView(com.example.R.layout.from_kotlin_qualified)
        setContentView(layoutResID = R.layout.from_kotlin_named)
        Dialog(this).setContentView(R.layout.from_kotlin_dialog)
        Helper().setContentView(R.layout.from_kotlin_own)
        setContentView(layoutInflater.inflate(R.layout.from_kotlin_two_args, null), ViewGroup.LayoutParams(1, 1))
        val id = R.layout.from_kotlin_variable
        setContentView(id)
        setContentView((R.layout.from_kotlin_paren))
        setContentView(if (savedInstanceState == null) R.layout.from_kotlin_if else R.layout.from_kotlin_if)
        setContentView(R.id.from_kotlin_id)
        LayoutInflater.from(this).inflate(R.layout.from_kotlin_inflate, null)
        Helper().setContentView { R.layout.from_kotlin_lambda }
        (this as? Activity)?.setContentView(R.layout.from_kotlin_safe)
        // setContentView(R.layout.from_kotlin_comment)
        val s = "setContentView(R.layout.from_kotlin_string)"
        setContentView(android.R.layout.simple_list_item_1)
    }
}

class Helper {
    fun setContentView(layout: Int) {}
    fun setContentView(block: () -> Int) {}
}

object R {
    object layout {
        const val content = 1
        const val from_kotlin_this = 2
        const val from_kotlin_qualified = 3
        const val from_kotlin_named = 4
        const val from_kotlin_dialog = 5
        const val from_kotlin_own = 6
        const val from_kotlin_two_args = 7
        const val from_kotlin_variable = 8
        const val from_kotlin_paren = 9
        const val from_kotlin_if = 10
        const val from_kotlin_inflate = 11
        const val from_kotlin_lambda = 12
        const val from_kotlin_safe = 13
    }
    object id {
        const val from_kotlin_id = 1
    }
}
