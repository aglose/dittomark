package com.example.other

// `RequiresOptIn` here is this package's own class (Own.kt), not kotlin.RequiresOptIn.
@RequiresOptIn
annotation class OtherFileUse

@kotlin.RequiresOptIn
annotation class QualifiedStillCounts
