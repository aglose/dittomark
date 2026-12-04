package test.pkg

import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.node.CompositionLocalConsumerModifierNode
import androidx.compose.ui.node.currentValueOf

val LocalThing = staticCompositionLocalOf { 0 }

class Consumer : Modifier.Node(), CompositionLocalConsumerModifierNode {
    val lazyValue by lazy { currentValueOf(LocalThing) }

    init {
        currentValueOf(LocalThing)
    }

    override fun onAttach() {
        currentValueOf(LocalThing)
        run { currentValueOf(LocalThing) }
        val f = { currentValueOf(LocalThing) }
    }

    override fun onDetach() {
        val x = currentValueOf(local = LocalThing)
    }

    override fun onReset() {
        currentValueOf(LocalThing)
    }

    fun other() {
        val y = lazy { currentValueOf(LocalThing) }
    }
}

class NotConsumer : Modifier.Node() {
    override fun onAttach() {}
}

class Qualified : Modifier.Node(), androidx.compose.ui.node.CompositionLocalConsumerModifierNode {
    constructor(a: Int) : super() {
        currentValueOf(LocalThing)
    }

    override fun onAttach() {
        this.currentValueOf(LocalThing)
    }
}

class Secondary : Modifier.Node(), CompositionLocalConsumerModifierNode {
    val prop = currentValueOf(LocalThing)
    override fun onDetach() {
        fun local() = currentValueOf(LocalThing)
    }
}

fun CompositionLocalConsumerModifierNode.ext() {
    val z by lazy { currentValueOf(LocalThing) }
}
