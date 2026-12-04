package app.pkg

import com.google.firebase.messaging.FirebaseMessagingService

class NoToken : FirebaseMessagingService() {
    override fun onCreate() {}
}

class WithToken : FirebaseMessagingService() {
    override fun onNewToken(token: String) {}
}

open class Base : FirebaseMessagingService() {
    override fun onNewToken(token: String) {}
}

class Derived : Base()

object Obj : FirebaseMessagingService()

abstract class Abs : FirebaseMessagingService()

class Nested : FirebaseMessagingService() {
    class Inner { fun onNewToken(t: String) {} }
    companion object { fun onNewToken(t: String) {} }
}

class Fq : com.google.firebase.messaging.FirebaseMessagingService()

val anon = object : FirebaseMessagingService() {}

class NotAService
