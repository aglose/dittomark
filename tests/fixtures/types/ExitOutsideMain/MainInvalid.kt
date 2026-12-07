package exitout.fqmain

import kotlin.system.exitProcess

fun main(args: Array<kotlin.String>) {
    exitProcess(0)
}

object PrivateHolder {
    private fun main() {
        exitProcess(0)
    }
}
