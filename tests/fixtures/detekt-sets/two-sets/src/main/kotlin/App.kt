package sample

import java.util.*

// TODO: remove this
// FIXME: and this
class App {
    fun Run_it(): Int {
        val timeout = 3000
        val message = "a message that is long enough to pass sixty characters in one line"
        println(message + UUID.randomUUID())
        return timeout + 7
    }
}
