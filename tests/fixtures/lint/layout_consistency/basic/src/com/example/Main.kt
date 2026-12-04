package com.example

import android.app.Activity
import android.os.Bundle
import android.view.View

class Main : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.main)
        val title = findViewById<View>(R.id.title)
        val button = findViewById<View>(R.id.button)
        val onlyLand: View? = findViewById(R.id.only_land)
        val shared = findViewById<View>(com.example.R.id.shared)
        val content = findViewById<View>(android.R.id.content)
        val list = findViewById<View>(android.R.id.list)
        val ids = intArrayOf(R.id.rare, R.id.common, R.id.half, R.id.twice, R.id.no_plus, R.id.single_only, R.id.list, R.id.decoded, R.id.other_ns, R.id.double)
        val notAnId = R.string.unreferenced_a
    }
}
