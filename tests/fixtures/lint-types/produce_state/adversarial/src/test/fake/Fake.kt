package test.fake

class ProduceStateScope
class MutableState {
    var value = 0
}

fun produceState(initialValue: Int, producer: () -> Unit) {}
