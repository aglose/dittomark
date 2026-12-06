package com.example

import android.annotation.SuppressLint
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleObserver
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry

open class CustomBodyLifecycle : Lifecycle() {
    override val currentState: State get() = State.RESUMED
    override fun addObserver(observer: LifecycleObserver) {}
    override fun removeObserver(observer: LifecycleObserver) {}

    @Composable
    fun ReadImplicit() {
        val s = currentState
    }
}

class SubBodyLifecycle : CustomBodyLifecycle() {
    @Composable
    fun ReadSuperAndRef() {
        val a = super.currentState
        val b = this@SubBodyLifecycle.currentState.isAtLeast(State.STARTED)
        val ref = Lifecycle::currentState
    }
}

class CustomCtorLifecycle(override val currentState: State) : Lifecycle() {
    override fun addObserver(observer: LifecycleObserver) {}
    override fun removeObserver(observer: LifecycleObserver) {}
}

class Unrelated {
    val currentState: String = "ok"
}

@Composable
fun PositiveCases(
    lifecycle: Lifecycle,
    owner: LifecycleOwner,
    nullable: Lifecycle?,
    customBody: CustomBodyLifecycle,
    customCtor: CustomCtorLifecycle,
    registry: LifecycleRegistry,
) {
    val a = lifecycle.currentState
    val b = owner.lifecycle.currentState
    val c = nullable?.currentState
    val d = with(lifecycle) { currentState }
    val e = customBody.currentState
    val f = customCtor.currentState
    val g = lifecycle.getCurrentState()
    registry.currentState = Lifecycle.State.RESUMED
    val h = registry.currentState
    1.let {
        lifecycle.currentState
    }
}

@Composable
fun ComposableLambdas(lifecycle: Lifecycle) {
    val l1: @Composable () -> Unit = {
        lifecycle.currentState
    }
    val l2 = @Composable {
        lifecycle.currentState
    }
    InlineHelper(
        inlineBlock = { lifecycle.currentState },
        noinlineBlock = { lifecycle.currentState },
        crossinlineBlock = { lifecycle.currentState },
    )
    l1()
    l2()
}

inline fun InlineHelper(
    inlineBlock: () -> Unit,
    noinline noinlineBlock: () -> Unit,
    crossinline crossinlineBlock: () -> Unit,
) {
    inlineBlock()
    noinlineBlock()
    crossinlineBlock()
}

val getterCheck: Lifecycle.State
    @Composable get() = LifecycleRegistry.createUnsafe(object : LifecycleOwner {
        override val lifecycle: Lifecycle get() = throw NotImplementedError()
    }).currentState

@Composable
fun NegativeCases(lifecycle: Lifecycle, unrelated: Unrelated) {
    val u = unrelated.currentState
    val currentState = "local"
    val l = currentState
    SideEffect {
        val s = lifecycle.currentState
    }
    LaunchedEffect(Unit) {
        val s = lifecycle.currentState
    }
    val cb = {
        lifecycle.currentState
    }
    cb()
}

fun NotComposable(lifecycle: Lifecycle) {
    val s = lifecycle.currentState
}

@Suppress("LifecycleCurrentStateInComposition")
@Composable
fun SuppressedKotlin(lifecycle: Lifecycle) {
    val s = lifecycle.currentState
}

@SuppressLint("LifecycleCurrentStateInComposition")
@Composable
fun SuppressedLint(lifecycle: Lifecycle) {
    val s = lifecycle.currentState
}
