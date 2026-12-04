package app.pkg

import android.content.Context
import androidx.credentials.CredentialManager
import androidx.credentials.GetCredentialRequest

class Repo(private val cm: CredentialManager, val ctx: Context) {
    val created = CredentialManager.create(ctx)
    val typed: CredentialManager = CredentialManager.create(ctx)

    suspend fun a(request: GetCredentialRequest) {
        cm.getCredential(ctx, request)
        created.getCredential(ctx, request)
        typed.getCredential(ctx, request)
        CredentialManager.create(ctx).getCredential(ctx, request)
        this.cm.getCredential(ctx, request)
        cm.getCredentialAsync(ctx, request, null, ctx.mainExecutor, object : androidx.credentials.CredentialManagerCallback<androidx.credentials.GetCredentialResponse, androidx.credentials.exceptions.GetCredentialException> {
            override fun onResult(result: androidx.credentials.GetCredentialResponse) {}
            override fun onError(e: androidx.credentials.exceptions.GetCredentialException) {}
        })
        val local = CredentialManager.create(ctx)
        local.getCredential(ctx, request)
    }

    suspend fun b(other: CredentialManager?, request: GetCredentialRequest) {
        other?.getCredential(ctx, request)
        other!!.getCredential(ctx, request)
    }

    fun getCredential(x: Int) = x

    fun c() {
        getCredential(1)
    }
}
