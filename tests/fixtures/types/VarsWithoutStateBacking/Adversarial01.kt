package adv1

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableIntState
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue

fun <T> mutableStateOf(value: T): MutableState<T> = TODO()

fun mutableIntStateOf(value: Int): MutableIntState = TODO()

@Composable
fun Remembered() {
    var a by remember { mutableStateOf(0) }
    var b by remember { mutableIntStateOf(0) }
    var c = remember { mutableStateOf(0) }
    a = 1
    b = 1
    println(c)
}

@Composable
fun InsideRemember() {
    val x = remember {
        var inner = 0
        inner++
        inner
    }
    println(x)
}

@Composable
fun InsideEffect() {
    LaunchedEffect(Unit) {
        var counter = 0
        counter++
    }
}

@Composable
fun LambdaVal() {
    val block = {
        var y = 0
        y++
    }
    block()
}

@Composable
fun TypedComposableLambda() {
    val content: @Composable () -> Unit = {
        var z = 0
        println(z)
    }
    content()
}

@Composable
fun LocalClass() {
    class Box {
        var v = 0
    }
    println(Box())
}

@Composable
fun LocalPlainFun() {
    fun helper() {
        var w = 0
        println(w)
    }
    helper()
}

@Composable
fun LocalComposableFun() {
    @Composable
    fun Helper() {
        var w = 0
        println(w)
    }
    Helper()
}

@Composable
fun Loops(items: List<Int>) {
    items.forEach {
        var sum = it
        println(sum)
    }
    items.filter {
        var keep = it > 0
        keep
    }
    for (item in items) {
        var copy = item
        println(copy)
    }
}

/** Doc */
@Composable
fun WithDoc() {
    /** A var with a doc comment. */
    var documented = 0
    // A plain comment.
    var commented = 0
    println(documented + commented)
}

@Composable
fun Lateinit() {
    lateinit var late: String
    late = ""
    println(late)
}

class Screen {
    var field = 0

    @Composable
    fun Content() {
        var local = field
        println(local)
    }
}

@Composable
fun AnonymousObject() {
    val o = object {
        var inside = 0
    }
    println(o)
}

@Composable
fun AnonymousFunction() {
    val f = fun() {
        var inAnon = 0
        println(inAnon)
    }
    f()
}

@Composable
fun Nested(items: List<Int>) {
    items.map { item ->
        items.forEach {
            var deep = item + it
            println(deep)
        }
    }
}

@Composable
fun WithMutableState(state: MutableState<Int>) {
    var viaState by state
    viaState = 2
}
