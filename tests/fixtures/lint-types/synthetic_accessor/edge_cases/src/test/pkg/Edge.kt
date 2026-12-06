package test.pkg

open class BaseWithPrivCtor private constructor() {
    class NestedSub : BaseWithPrivCtor()
}

class OuterProps(private val ctorProp: Int) {
    private var customSetterProp: Int = 0
        set(value) {
            field = value
        }

    private var customGetterAndSetter: Int = 0
        get() = field + 1
        set(value) {
            field = value
        }

    private var customGetterOnly: Int = 0
        get() = field + 1

    private val isFlag: Boolean
        get() = true

    private var isVarFlag: Boolean = false
        set(v) {
            field = v
        }

    private fun privHelper() {}

    private fun makeInner(): InnerProps = InnerProps()

    inner class InnerProps {
        private fun innerPriv() {}

        fun test() {
            val a = ctorProp
            val b = customSetterProp
            customSetterProp = 10
            val c = customGetterAndSetter
            customGetterAndSetter = 20
            val d = customGetterOnly
            customGetterOnly = 30
            val e = isFlag
            isVarFlag = true
            val f = isVarFlag
            val ref = ::privHelper
            ref()
            makeInner().innerPriv()
        }
    }

    companion object {
        fun accessFromComp(o: OuterProps) {
            val x = o.customGetterOnly
            val y = o.customSetterProp
            o.customSetterProp = 5
        }
    }
}

private fun filePrivateFun() {}
private val filePrivateVal: Int
    get() = 1

fun topLevelCaller() {
    filePrivateFun()
    val x = filePrivateVal
}

class FileAccessor {
    fun call() {
        val x = filePrivateVal
    }
}
