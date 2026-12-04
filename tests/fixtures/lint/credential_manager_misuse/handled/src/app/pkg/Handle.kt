package app.pkg

import androidx.credentials.exceptions.NoCredentialException

fun handle(e: Exception): Boolean = e is NoCredentialException
