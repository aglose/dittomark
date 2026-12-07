package c10
import org.junit.Test

class C {
    @Test
    fun cyclic() { a() }
    fun a() { b() }
    fun b() { a() }
}
