package com.example

import androidx.navigation.NavDeepLink
import androidx.navigation.NavDeepLinkDslBuilder
import androidx.navigation.navDeepLink

object Route

val empty: NavDeepLink = navDeepLink { }
val emptyComment = navDeepLink {
    // nothing yet
}
val emptyNamed = navDeepLink(deepLinkBuilder = {})
val full = navDeepLink { uriPattern = "x://y" }
val unit = navDeepLink { Unit }
val qualified = androidx.navigation.navDeepLink {}
val typed = navDeepLink<Route>(basePath = "x://") {}
val typedNoLambda = navDeepLink<Route>("x://")
val arrow = navDeepLink { -> }
val nested = listOf(navDeepLink { }, navDeepLink { action = "a" })
val semicolon = navDeepLink { ; }

@Suppress("EmptyNavDeepLink")
val suppressed = navDeepLink { }

fun builder(b: NavDeepLinkDslBuilder) {
    b.navDeepLink { }
}
