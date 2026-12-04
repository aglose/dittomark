package app.c

import com.google.firebase.messaging.FirebaseMessagingService

fun outer() {
    open class LocalBase : FirebaseMessagingService() {
        override fun onNewToken(token: String) {}
    }
    class LocalSub : LocalBase()
}

class Shadow {
    open class FirebaseMessagingService
    class NotFirebase : FirebaseMessagingService()
}

interface I
class Multi : I, FirebaseMessagingService()

class Expr : FirebaseMessagingService() {
    override fun onNewToken(token: String) = Unit
}
