package com.example.crash

import androidx.navigation.NavDeepLinkDslBuilder
import androidx.navigation.navDeepLink

val b: NavDeepLinkDslBuilder.() -> Unit = {}
val before3 = navDeepLink { }
val ref = navDeepLink(b)
val after3 = navDeepLink { }
