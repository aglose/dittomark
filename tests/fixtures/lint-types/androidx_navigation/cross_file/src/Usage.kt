package com.example.navcross

import androidx.navigation.NavController
import androidx.navigation.NavDeepLink
import androidx.navigation.NavDestinationBuilder
import androidx.navigation.NavGraphBuilder
import androidx.navigation.NavigatorProvider
import androidx.navigation.createGraph
import androidx.navigation.navigation

fun wireGraph(
    navController: NavController,
    builder: NavGraphBuilder,
    provider: NavigatorProvider,
    destBuilder: NavDestinationBuilder<androidx.navigation.NavDestination>,
    deepLinkBuilder: NavDeepLink.Builder
) {
    // Cross-file MissingSerializableAnnotation & MissingKeepAnnotation
    builder.navigation<CrossMissingSer>(startDestination = CrossOkObject) {}
    builder.navigation<CrossRouteWithEnum>(startDestination = CrossOkObject) {}
    destBuilder.deepLink<CrossMissingSer>(basePath = "https://example.com")
    deepLinkBuilder.setUriPattern<CrossMissingSer>(basePath = "https://example.com")
    NavGraphBuilder(provider, CrossOkObject, CrossMissingSer::class, emptyMap())

    // Qualified class reference in startDestination and navigate
    navController.createGraph(startDestination = com.example.navcross.CrossRouteWithCompanion) {}
    navController.navigate(com.example.navcross.CrossRouteWithCompanion)
}
