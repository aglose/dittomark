package app.pkg

import android.os.Bundle
import com.google.android.libraries.identity.googleid.GoogleIdTokenCredential as Credential

fun handle(data: Bundle): String = Credential.createFrom(data).idToken
