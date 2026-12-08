package test.pkg

import android.app.Activity
import android.content.Context
import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.RememberObserver
import androidx.compose.runtime.retain.retain
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView

// An explicit import beats the same-package `retain`s declared in SamePackage.kt.
@Composable
fun ExplicitWins(ctx: Context, view: View) {
    retain("k") { ctx }
    retain { view }
    retain(view) { 1 }
}

@Composable
fun Locals() {
    retain { LocalContext.current }
    retain { LocalView.current }
    val ctx = LocalContext.current
    retain(ctx) { "s" }
    retain { ctx as Activity }
}

class Scope {
    fun <T> retain(calculation: () -> T): T = calculation()
}

class ExtScope

fun <T> ExtScope.retain(calculation: () -> T): T = calculation()

@Composable
fun MemberWins(scope: Scope, ext: ExtScope, ctx: Context) {
    with(scope) { retain { ctx } }
    scope.retain { ctx }
    with(ext) { retain { ctx } }
    ext.retain { ctx }
}

@Composable
fun ParameterWins(retain: (() -> Context) -> Context, ctx: Context) {
    retain { ctx }
}

@Composable
fun LocalVariableWins(ctx: Context) {
    val retain = { f: () -> Context -> f() }
    retain { ctx }
}

@Composable
fun LocalClassWins(ctx: Context) {
    class retain(val f: () -> Context)
    retain { ctx }
}

object ObsObj : RememberObserver {
    override fun onRemembered() {}
    override fun onForgotten() {}
    override fun onAbandoned() {}
}

enum class ObsEnum : RememberObserver {
    A;

    override fun onRemembered() {}
    override fun onForgotten() {}
    override fun onAbandoned() {}
}

class Outer {
    class InnerObs : RememberObserver {
        override fun onRemembered() {}
        override fun onForgotten() {}
        override fun onAbandoned() {}
    }

    companion object : RememberObserver {
        override fun onRemembered() {}
        override fun onForgotten() {}
        override fun onAbandoned() {}
    }
}

@Composable
fun Objects() {
    retain { ObsObj }
    retain { ObsEnum.A }
    retain { Outer.InnerObs() }
    retain { Outer }
    retain { Outer.Companion }
    retain(ObsObj) { 1 }
}

class MyView(c: Context) : View(c) {
    @Composable
    fun Content() {
        retain(this) { 1 }
        retain { this }
        retain { this@MyView.context }
    }
}

@Suppress("RetainLeaksContext")
@Composable
fun SuppressedFun(ctx: Context) {
    retain { ctx }
}

@android.annotation.SuppressLint("RetainLeaksContext")
@Composable
fun SuppressLintFun(ctx: Context) {
    retain { ctx }
}

@Composable
fun SuppressedStatement(ctx: Context) {
    @Suppress("RetainLeaksContext")
    val x = retain { ctx }
    @Suppress("RetainRememberObserver")
    val y = retain { ObsObj }
}
