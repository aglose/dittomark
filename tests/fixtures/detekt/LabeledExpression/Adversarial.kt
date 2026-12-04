class Foo {
    inner class Bar {
        fun f(xs: List<Int>) {
            println("$this@Foo")
            println("${this@Foo}")
            println("$this@Bar ${this@Bar}")
            println("${xs.map m@{ return@m 1 }}")
            val s = """$this@Bar"""
            xs.forEach @Ann l@{ return@l }
            xs.forEach l@ @Ann { return@l }
            l2@ xs.forEach { }
            val q = (l3@ 1)
            val w = l4@ l5@ 2
        }
    }
}
annotation class Ann
