package test.pkg

class Empty {}

open class Base {
    open fun greet() {}
}

class Child : Base() {
    public override fun greet(): Unit {
        val x = 1;
        val y = 2;
        println(x + y);
    }

    suspend private fun helper(): Unit {
        println("hi");
    }
}
