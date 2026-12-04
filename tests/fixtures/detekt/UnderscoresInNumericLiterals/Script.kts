import java.io.Serializable

val serialVersionUID = 100000L
val big = 1000000
println(123456)

class S : Serializable {
    val serialVersionUID = 100000L
    companion object {
        val serialVersionUID = 100000L
    }
}
