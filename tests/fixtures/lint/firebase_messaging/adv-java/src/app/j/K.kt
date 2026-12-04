package app.j

import com.google.firebase.messaging.*

class ShadowedByJava : FirebaseMessagingService()

class Explicit : com.google.firebase.messaging.FirebaseMessagingService()
