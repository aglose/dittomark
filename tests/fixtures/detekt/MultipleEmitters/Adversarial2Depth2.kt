package p

import androidx.compose.runtime.Composable

enum class Holder2(val any: Any) {
    One(object {
        @Composable
        fun Foo() {
            remember { 1 }
        }
    }),
}

val wrapped2 = (object {
    fun host() {
        class Deep {
            @Composable
            fun Foo() {
                Text("emits")
            }
        }
    }
})

@Composable
fun Bar2(modifier: Modifier = Modifier) {
    Foo()
    Text("x", modifier = modifier)
}
