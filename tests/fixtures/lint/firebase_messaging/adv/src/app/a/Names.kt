package app.a

import com.google.firebase.messaging.FirebaseMessagingService

class JvmNamed : FirebaseMessagingService() {
    @JvmName("onNewToken")
    fun other(t: String) {}
}

class Renamed : FirebaseMessagingService() {
    @JvmName("renamed")
    fun onNewToken(t: String, x: Int) {}
}

class InternalToken : FirebaseMessagingService() {
    internal fun onNewToken(t: String, x: Int) {}
}

class PrivateToken : FirebaseMessagingService() {
    private fun onNewToken(t: String, x: Int) {}
}

class Backticked : FirebaseMessagingService() {
    override fun `onNewToken`(token: String) {}
}

class PropertyToken : FirebaseMessagingService() {
    val onNewToken: String = ""
}

class GetterNamed : FirebaseMessagingService() {
    val x: Int
        @JvmName("onNewToken") get() = 1
}

class ExtToken : FirebaseMessagingService() {
    fun String.onNewToken() {}
}

class StaticCompanion : FirebaseMessagingService() {
    companion object {
        @JvmStatic fun onNewToken(t: String, x: Int) {}
    }
}

class `Spaced Service` : FirebaseMessagingService()

@Suppress("MissingFirebaseInstanceTokenRefresh")
class Suppressed : FirebaseMessagingService()

class Holder {
    companion object : FirebaseMessagingService()
    object Named : FirebaseMessagingService()
    inner class InnerSvc : FirebaseMessagingService()
}

val lambda = run {
    object : FirebaseMessagingService() {
        override fun onNewToken(token: String) {}
    }
}

fun f() = listOf(object : FirebaseMessagingService() {}, 1)

class Gen<T> : FirebaseMessagingService()

class Sub2 : Gen<String>()
