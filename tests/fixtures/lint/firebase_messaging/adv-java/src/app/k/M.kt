package app.k

import com.google.firebase.messaging.FirebaseMessagingService

class Published : FirebaseMessagingService() {
    @PublishedApi internal fun onNewToken(t: String, x: Int) {}
}

class InternalJvmNamed : FirebaseMessagingService() {
    @JvmName("onNewToken") internal fun foo(t: String, x: Int) {}
}

class StaticProp : FirebaseMessagingService() {
    companion object {
        @JvmStatic @get:JvmName("onNewToken") val p: Int = 1
    }
}

class NonStaticProp : FirebaseMessagingService() {
    companion object {
        @get:JvmName("onNewToken") val p: Int = 1
    }
}

class SetterNamed : FirebaseMessagingService() {
    var q: Int = 1
        @JvmName("onNewToken") set(v) { field = v }
}

class ObjStatic : FirebaseMessagingService() {
    object Named {
        @JvmStatic fun onNewToken(t: String, x: Int) {}
    }
}

class ExpressionBodied : FirebaseMessagingService() {
    fun onNewToken(t: String, x: Int) = Unit
}

abstract class AbstractToken : FirebaseMessagingService() {
    abstract fun onNewToken(t: String, x: Int)
}
