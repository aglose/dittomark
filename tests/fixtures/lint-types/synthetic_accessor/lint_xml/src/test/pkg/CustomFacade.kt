@file:JvmName("CustomFacade")

package test.pkg

private fun customTopFun() {}

object SingletonHolder {
    private val objProp: Int
        get() = 7

    private fun objFun() {}

    class NestedInObject {
        fun access() {
            objFun()
            val x = objProp
        }
    }
}

class CustomFacadeCaller {
    fun call() {
        customTopFun()
    }
}
