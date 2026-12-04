package app.pkg

import android.content.Context
import androidx.credentials.GetCredentialRequest

val topManager = androidx.credentials.CredentialManager.create(TODO())

class NotAManager {
    suspend fun getCredential(ctx: Context, r: GetCredentialRequest) = Unit
}

suspend fun more(ctx: Context, request: GetCredentialRequest, other: NotAManager) {
    topManager.getCredential(ctx, request)
    other.getCredential(ctx, request)
    (topManager).getCredential(ctx, request)
    val shadow = other
    shadow.getCredential(ctx, request)
}
