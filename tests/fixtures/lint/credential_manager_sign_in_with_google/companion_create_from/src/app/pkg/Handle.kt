package app.pkg

import android.os.Bundle

fun handle(data: Bundle): String =
    com.google.android.libraries.identity.googleid.GoogleIdTokenCredential.Companion.createFrom(data).idToken
