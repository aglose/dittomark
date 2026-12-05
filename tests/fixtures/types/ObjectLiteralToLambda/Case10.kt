package c10

interface Sam {
    val foo: Int
}
val a = object : Sam {
    override val foo = 1
}
