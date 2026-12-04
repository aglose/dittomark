package app.star

import com.google.firebase.messaging.*
import app.other.FirebaseMessagingService as Other

class ViaStar : FirebaseMessagingService()
class ViaOther : Other()

class Outer {
    open class In : FirebaseMessagingService() {
        override fun onNewToken(token: String) {}
    }
    class In2 : In()
}

fun local() {
    class Local : FirebaseMessagingService()
}
