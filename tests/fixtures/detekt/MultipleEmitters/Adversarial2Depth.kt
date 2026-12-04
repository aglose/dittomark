package p

import androidx.compose.runtime.Composable

enum class Holder(val any: Any) {
    One(object {
        @Composable
        fun Foo() {
            Text("emits")
        }
    }),
}

val wrapped = (object {
    fun host() {
        class Deep {
            @Composable
            fun Foo() {
                remember { 1 }
            }
        }
    }
})

@Composable
fun Bar(modifier: Modifier = Modifier) {
    Foo()
    Text("x", modifier = modifier)
}
