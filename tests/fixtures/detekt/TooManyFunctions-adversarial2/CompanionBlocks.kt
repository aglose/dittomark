package fixtures.toomanyfunctions.adversarial2

// `companion { }` blocks (a preview feature) are not declarations of the class.
class WithBlock {
    companion {
        fun a() {}
        fun b() {}
    }
    fun c() {}
}

class OnlyBlock {
    /** doc */
    companion {
        fun a() {}
    }
}

object ObjWithBlock {
    companion {
        fun a() {}
    }
}

class WithBoth {
    companion object {
        fun a() {}
    }
    companion {
        fun b() {}
    }
}
