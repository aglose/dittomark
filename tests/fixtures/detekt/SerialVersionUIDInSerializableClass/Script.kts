import java.io.Serializable

class S : Serializable
object O : Serializable
class Ok : Serializable {
    companion object {
        private const val serialVersionUID = 1L
    }
}
val o = object : Serializable {}
