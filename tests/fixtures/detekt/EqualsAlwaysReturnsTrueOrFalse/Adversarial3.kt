package p

class D1(val a: Int, val b: Int) {
    companion {
        fun equals(x: Int) = true
        override fun hashCode() = 1
        lateinit var z: String
        val q = 3..1
    }
    override fun equals(other: Any?) = a == 1
    override fun hashCode() = b
}

class D2 {
    companion {
        override fun equals(other: Any?) = true
    }
}

class {
    override fun equals(other: Any?) = true
}

class D3 {
    /** doc */
    // plain
    companion object {
        override fun equals(other: Any?) = true
    }
}

class D4 {
    @A companion object {
        override fun hashCode() = 1
    }
}

class D5 {
    companion object;
    private companion object { override fun hashCode() = 1 }
}
