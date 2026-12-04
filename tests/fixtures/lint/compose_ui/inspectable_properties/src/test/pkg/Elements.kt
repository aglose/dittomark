package test.pkg

import androidx.compose.ui.Modifier
import androidx.compose.ui.node.ModifierNodeElement
import androidx.compose.ui.platform.InspectorInfo

class MyNode : Modifier.Node()

data class Missing(val x: Int) : ModifierNodeElement<MyNode>() {
    override fun create() = MyNode()
    override fun update(node: MyNode) {}
}

class Overrides : ModifierNodeElement<MyNode>() {
    override fun create() = MyNode()
    override fun update(node: MyNode) {}
    override fun hashCode() = 0
    override fun equals(other: Any?) = false
    override fun InspectorInfo.inspectableProperties() {
        name = "overrides"
    }
}

class WrongSignature : ModifierNodeElement<MyNode>() {
    override fun create() = MyNode()
    override fun update(node: MyNode) {}
    override fun hashCode() = 0
    override fun equals(other: Any?) = false
    fun inspectableProperties() {}
}

class Qualified : androidx.compose.ui.node.ModifierNodeElement<MyNode>() {
    override fun create() = MyNode()
    override fun update(node: MyNode) {}
    override fun hashCode() = 0
    override fun equals(other: Any?) = false
}

abstract class AbstractElement : ModifierNodeElement<MyNode>()

object Singleton : ModifierNodeElement<MyNode>() {
    override fun create() = MyNode()
    override fun update(node: MyNode) {}
}

val anonymous = object : ModifierNodeElement<MyNode>() {
    override fun create() = MyNode()
    override fun update(node: MyNode) {}
    override fun hashCode() = 0
    override fun equals(other: Any?) = false
}

class Outer {
    private data class
        Nested(val y: Int) : ModifierNodeElement<MyNode>() {
        override fun create() = MyNode()
        override fun update(node: MyNode) {}
    }
}
