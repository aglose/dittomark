package com.example

import android.annotation.SuppressLint
import android.app.Application
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewmodel.compose.viewModel

open class MyViewModel() : ViewModel() {
    constructor(name: String) : this()
    companion object {
        operator fun invoke(flag: Boolean): MyViewModel = MyViewModel()
    }
}

class SubViewModel : MyViewModel()

class MyAndroidVm(app: Application) : AndroidViewModel(app)

class GenericVm<T>(val x: T) : ViewModel()

object Outer {
    class NestedVm : ViewModel()
}

typealias VmAlias = MyViewModel

fun MyViewModel(count: Int): MyViewModel = MyViewModel()

class PlainClass

@Composable
fun PositiveCases(app: Application) {
    val a = MyViewModel()
    val b = MyViewModel("secondary")
    val c = SubViewModel()
    val d = AndroidViewModel(app)
    val e = MyAndroidVm(app)
    val f = GenericVm("hello")
    val g = Outer.NestedVm()
    val h = com.example.MyViewModel()
    val i = VmAlias()
    val j = object : ViewModel() {}
    1.let {
        MyViewModel()
    }
}

@Composable
fun ComposableLambdas() {
    val l1: @Composable () -> Unit = {
        MyViewModel()
    }
    val l2 = @Composable {
        MyViewModel()
    }
    InlineVmHelper(
        inlineBlock = { MyViewModel() },
        noinlineBlock = { MyViewModel() },
        crossinlineBlock = { MyViewModel() },
    )
    l1()
    l2()
}

inline fun InlineVmHelper(
    inlineBlock: () -> Unit,
    noinline noinlineBlock: () -> Unit,
    crossinline crossinlineBlock: () -> Unit,
) {
    inlineBlock()
    noinlineBlock()
    crossinlineBlock()
}

val vmGetter: ViewModel
    @Composable get() = MyViewModel()

@Composable
fun NegativeCases() {
    val p = PlainClass()
    val factory = MyViewModel(42)
    val companionInvoke = MyViewModel(true)
    val proper = viewModel<MyViewModel>()
    val properFactory = viewModel { MyViewModel() }
    val remembered = remember { MyViewModel() }
    SideEffect {
        MyViewModel()
    }
    LaunchedEffect(Unit) {
        MyViewModel()
    }
    val cb = { MyViewModel() }
    cb()
}

fun NotComposable() {
    MyViewModel()
}

class OuterWithInner {
    inner class InnerVm : ViewModel()
}

@Composable
fun AdversarialCases(outer: OuterWithInner) {
    val a = outer.InnerVm()
    val b = CrossFileViewModel()
    val ref = ::MyViewModel
}

fun NonComposableWithLocalComposable() {
    @Composable
    fun LocalComp() {
        MyViewModel()
    }
    LocalComp()
}

@Suppress("ViewModelConstructorInComposable")
@Composable
fun SuppressedKotlin() {
    MyViewModel()
}

@SuppressLint("ViewModelConstructorInComposable")
@Composable
fun SuppressedLint() {
    MyViewModel()
}
