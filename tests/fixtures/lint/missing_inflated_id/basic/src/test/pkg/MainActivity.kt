package test.pkg

import android.app.Activity
import android.os.Bundle
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.TextView

class MainActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)
        findViewById<TextView>(R.id.present)
        findViewById<TextView>(R.id.missing)
        requireViewById<TextView>(R.id.missing2)
        findViewById<TextView>((R.id.missing3))
        findViewById<View>(android.R.id.content)
        findViewById<View>(R.string.present)
        val id = R.id.missing4
        findViewById<View>(id)
        var vid = R.id.missing5
        findViewById<View>(vid)
        findViewById<View>(R.id.dotted_name)
        findViewById<View>(R.id.bare)
        findViewById<View>(R.id.plain)
        findViewById<View>(R.id.auto_ns)
        findViewById<View>(R.id.no_ns)
        findViewById<View>(R.id.suffix)
        if (savedInstanceState != null) { findViewById<View>(R.id.in_if) }
        run { findViewById<View>(R.id.in_lambda) }
        when (savedInstanceState) {
            null -> { findViewById<View>(R.id.in_when) }
            else -> findViewById<View>(R.id.in_when2)
        }
        try { findViewById<View>(R.id.in_try) } finally { }
        for (i in 0..1) { findViewById<View>(R.id.in_for) }
        val x = findViewById<View>(R.id.in_initializer)
        findViewById<View>(id = R.id.named_arg)
    }

    fun other() {
        findViewById<View>(R.id.missing)
        setContentView(R.layout.with_include)
        findViewById<View>(R.id.anything)
    }

    fun third() {
        findViewById<View>(R.id.nothing_here)
        setContentView(R.layout.activity_main)
    }

    fun fourth() {
        this.setContentView(R.layout.activity_main)
        findViewById<View>(R.id.missing)
    }

    fun fifth() {
        setContentView(R.layout.unknown_layout)
        findViewById<View>(R.id.missing)
    }

    fun sixth() {
        setContentView(R.layout.multi)
        findViewById<View>(R.id.land_only)
        findViewById<View>(R.id.nowhere)
    }

    fun seventh() {
        setContentView(R.layout.alias)
        findViewById<View>(R.id.present)
    }

    fun eighth() {
        setContentView(android.R.layout.simple_list_item_1)
        findViewById<View>(R.id.missing)
    }

    fun ninth() {
        val layout = R.layout.activity_main
        setContentView(layout)
        findViewById<View>(R.id.via_val)
    }

    fun tenth() {
        setContentView(test.pkg.R.layout.activity_main)
        findViewById<View>(test.pkg.R.id.qualified_missing)
    }

    fun eleventh() = findViewById<View>(R.id.expression_body)
}

class Frag {
    fun create(inflater: LayoutInflater, parent: ViewGroup?): View {
        val view = inflater.inflate(R.layout.activity_main, parent, false)
        view.findViewById<TextView>(R.id.missing)
        view.findViewById<TextView>(R.id.present)
        (view).findViewById<TextView>(R.id.missing6)
        view?.findViewById<TextView>(R.id.missing7)
        val v2 = (LayoutInflater.from(null).inflate(R.layout.activity_main, null))
        v2.findViewById<View>(R.id.missing8)
        val v3 = inflater.inflate(R.layout.activity_main, parent, false).rootView
        v3.findViewById<View>(R.id.missing9)
        parent!!.findViewById<View>(R.id.x)
        var v4: View = inflater.inflate(R.layout.activity_main, null)
        v4 = inflater.inflate(R.layout.with_include, null)
        v4.findViewById<View>(R.id.var_initializer)
        val v5 = View.inflate(null, R.layout.activity_main, null)
        v5.findViewById<View>(R.id.missing11)
        return view
    }

    fun shadow(inflater: LayoutInflater, view: View) {
        run {
            view.findViewById<View>(R.id.missing)
        }
    }

    fun lambdaShadow(inflater: LayoutInflater) {
        val view = inflater.inflate(R.layout.activity_main, null)
        listOf<View>().forEach { view -> view.findViewById<View>(R.id.missing) }
        listOf<View>().forEach { it.findViewById<View>(R.id.missing) }
        run { view.findViewById<View>(R.id.missing10) }
        val obj = object {
            fun f() = view.findViewById<View>(R.id.in_object)
        }
    }
}
