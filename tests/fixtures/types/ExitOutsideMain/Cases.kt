package exitout

import kotlin.system.exitProcess

fun helper() {
    System.exit(0)
    Runtime.getRuntime().exit(1)
    Runtime.getRuntime().halt(2)
    kotlin.system.exitProcess(3)
    exitProcess(4)
}

fun main() {
    exitProcess(0)
    System.exit(0)
    fun nested() {
        exitProcess(1)
    }
    run {
        exitProcess(0)
    }
}

object ObjApp {
    @JvmStatic
    fun main(args: Array<String>) {
        exitProcess(0)
    }
}

object ObjAppNoStatic {
    fun main(args: Array<String>) {
        exitProcess(0)
    }
}

class WithCompanion {
    companion object {
        @kotlin.jvm.JvmStatic
        fun main(args: Array<String>) {
            exitProcess(0)
        }
    }
}

class CustomExit {
    fun exitProcess(code: Int) = code
    fun run() {
        exitProcess(0)
    }
}
