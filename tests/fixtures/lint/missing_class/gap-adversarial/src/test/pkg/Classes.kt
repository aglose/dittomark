@file:JvmName("Facade")

package test.pkg

import android.app.Activity
import android.app.Application

class App : Application()

class MainActivity : Activity()

object ObjAct

class Holder {
    companion object
    class Nested {
        class Deeper : Activity()
    }
    inner class Inner
}

typealias AliasAct = MainActivity

fun local() {
    class LocalAct : Activity()
}

enum class EnumAct { A }

annotation class Annot

interface IfaceAct

fun facadeFunction() = Unit
