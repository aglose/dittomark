package s12

class Foo {
    companion {
        val Bad_Companion_Block = 1
        private val _ok = 1
        const val lower_const = 1
        fun f() { val Local_In_Block = 1 }
    }
}

object Holder {
    companion {
        val Bad_In_Object_Block = 1
    }
}

class Bar {
    companion {
        val Bad_In_Bar_Block = 1
    }
    val Bad_In_Bar = 1
}

object Obj {
    companion {
        val _objBlock = 1
        private val __privBlock = 1
        const val lower_block = 1
    }
}

class Plain {
    companion {
        val _classBlock = 1
    }
    companion object {
        companion {
            val _nestedBlock = 1
        }
    }
}

enum class E {
    A {
        companion {
            val _entryBlock = 1
        }
    };
}
