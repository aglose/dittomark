package test.pkg

import android.app.Activity
import android.view.View

fun Blocks.ext() { setContentView(R.layout.activity_main); findViewById<View>(R.id.ext_fun) }
fun <T : Activity> T.ext2() { setContentView(R.layout.activity_main); findViewById<View>(R.id.generic_ext) }
val Blocks.extProp: View get() { setContentView(R.layout.activity_main); return findViewById<View>(R.id.ext_prop) }

class Blocks : Activity() {
    init {
        setContentView(R.layout.activity_main)
        findViewById<View>(R.id.in_init)
    }

    val prop: View get() { setContentView(R.layout.activity_main); return findViewById<View>(R.id.in_getter) }

    fun varNoReassign() {
        var lay = R.layout.activity_main
        setContentView(lay)
        findViewById<View>(R.id.var_no_reassign)
    }

    fun lambdas() {
        run {
            findViewById<View>(R.id.lambda_last)
            setContentView(R.layout.activity_main)
        }
        run {
            setContentView(R.layout.activity_main)
            findViewById<View>(R.id.lambda_first)
        }
        also { setContentView(R.layout.activity_main); findViewById<View>(R.id.also1); println() }
        with(this) { setContentView(R.layout.activity_main); findViewById<View>(R.id.with1); println() }
        listOf(this).forEach { if (true) { setContentView(R.layout.activity_main); findViewById<View>(R.id.if_in_lambda) } }
        listOf(this).forEach { fun local() { setContentView(R.layout.activity_main); findViewById<View>(R.id.local_fun_in_lambda) } }
        listOf(this).forEach(fun(x: Blocks) { setContentView(R.layout.activity_main); findViewById<View>(R.id.anon_arg_this) })
    }

    fun nsInclude() {
        setContentView(R.layout.ns_include)
        findViewById<View>(R.id.via_ns_include)
    }

    fun afterIf() {
        if (true) setContentView(R.layout.with_include)
        setContentView(R.layout.activity_main)
        findViewById<View>(R.id.after_if)
    }

    fun parenStatement() {
        (setContentView(R.layout.activity_main))
        findViewById<View>(R.id.paren_stmt)
    }

    fun constantIf() {
        setContentView(if (true) R.layout.activity_main else R.layout.with_include)
        findViewById<View>(if (false) R.id.present else R.id.if_false_branch)
    }

    fun chainedVals() {
        val view = layoutInflater.inflate(R.layout.activity_main, null)
        view.findViewById<View>(R.id.recv_local)
        val l = R.layout.activity_main
        val l2 = l
        setContentView(l2)
        findViewById<View>(R.id.chain_val)
    }

    fun param(id: Int) {
        setContentView(R.layout.activity_main)
        findViewById<View>(id)
        if (id > 0) {
            val id = R.id.shadowing_local
            findViewById<View>(id)
        }
    }

    fun others(other: Blocks): View {
        fun local() { setContentView(R.layout.activity_main); findViewById<View>(R.id.local_fun) }
        setContentView(R.layout.activity_main)
        val t: View? = findViewById(R.id.inferred_type)
        findViewById<View>(R.id.chained).setOnClickListener(null)
        val r = Runnable { }
        listOf(this).forEach { }
        findViewById<View>(R.id.after_lambdas)
        when {
            true -> { if (true) { } ; findViewById<View>(R.id.when_braces) }
        }
        do { findViewById<View>(R.id.do_body) } while (false)
        while (false) findViewById<View>(R.id.while_nobrace)
        try { } catch (e: Exception) { findViewById<View>(R.id.in_catch) } finally { findViewById<View>(R.id.in_finally) }
        for (i in 0..1) findViewById<View>(R.id.for_nobrace)
        val x = if (true) findViewById<View>(R.id.if_nobrace) else null
        val y = object : Runnable { override fun run() { findViewById<View>(R.id.obj_method) } }
        val z = object { val p = findViewById<View>(R.id.obj_prop) }
        return findViewById<View>(R.id.in_return)
    }

    inner class In { fun f() { setContentView(R.layout.activity_main); findViewById<View>(R.id.inner_class) } }

    fun local() {
        setContentView(R.layout.activity_main)
        class L { fun h() = findViewById<View>(R.id.local_class_expr_body) }
        class L2 { val p = findViewById<View>(R.id.local_class_prop) }
        val o2 = object { fun h() = findViewById<View>(R.id.obj_expr_body) }
        val o3 = object { val q get() = findViewById<View>(R.id.obj_getter_expr) }
        fun localExpr() = findViewById<View>(R.id.local_fun_expr)
        fun localDefault(v: View? = findViewById<View>(R.id.local_default_param)) = v
    }
}
