package app.b

import com.google.firebase.messaging.*
import com.google.firebase.messaging.FirebaseMessagingService as Fms

class ViaAlias : Fms()

class HiddenByAlias : FirebaseMessagingService()
