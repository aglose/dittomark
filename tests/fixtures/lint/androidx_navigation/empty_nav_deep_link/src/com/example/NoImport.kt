package com.example.noimport

// Not imported: the call resolves to nothing, and lint does not visit it.
val unresolved = navDeepLink { }
