package p

import androidx.compose.runtime.Composable

enum class Screens(val content: Any) {
    Home(object {
        @Composable
        fun Inner() {
            Text("in enum entry argument object")
        }
    }),
    Away(object : Base() {
        @Composable
        fun Inner2() {
            Text("in enum entry argument object 2")
        }
    }) {
        @Composable
        fun EntryMember() {
            Text("enum entry body member")
        }
    },
}

class Sub : Base(object {
    @Composable
    fun InSuperCall() {
        Text("in super call argument")
    }
})

class Del : Iface by (object : Iface {
    @Composable
    fun InDelegate() {
        Text("in delegate")
    }
})

val top = object {
    @Composable
    fun InTopObject() {
        Text("x")
    }
}

class Outer {
    fun f() {
        class Local {
            @Composable
            fun InLocalClass() {
                Text("x")
            }
        }
    }
    init {
        val o = object {
            @Composable
            fun InInit() {
                Text("x")
            }
        }
    }
    val p = run {
        object {
            @Composable
            fun InRun() {
                Text("x")
            }
        }
    }
    companion object {
        @Composable
        fun InCompanion() {
            Text("x")
        }
    }
}

class Primary @Composable constructor(val x: Unit = Text("default emits")) {
    @Composable
    internal constructor(y: Int, z: Unit = Text("z")) : this()
}

@Composable
fun DefaultEmits(x: Unit = Text("default")) {}

@Composable
fun AnnotationEmits(@Ann(Text("in annotation")) x: Int) {}
