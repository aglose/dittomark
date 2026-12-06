package com.example.nav

import android.annotation.SuppressLint
import androidx.annotation.Keep
import androidx.navigation.ActivityNavigator
import androidx.navigation.ActivityNavigatorDestinationBuilder
import androidx.navigation.NavController
import androidx.navigation.NavDestinationBuilder
import androidx.navigation.NavGraph
import androidx.navigation.NavGraphBuilder
import androidx.navigation.Navigator
import androidx.navigation.NavigatorProvider
import androidx.navigation.activity
import androidx.navigation.createGraph
import androidx.navigation.navDeepLink
import androidx.navigation.navigation
import kotlinx.serialization.Serializable

@Serializable
data class ValidRoute(val id: Int)

@Serializable
object ValidObjectRoute

@Serializable
class RouteWithCompanion {
    companion object
}

@Serializable
class RouteWithNamedCompanion {
    companion object Named
}

interface RouteInterface

class MissingSerClass(val id: Int)
object MissingSerObject

enum class UnkeptEnum { A, B }

@Keep
enum class KeptEnum { X, Y }

@Serializable
data class RouteWithEnums(
    val bad: UnkeptEnum,
    val good: KeptEnum
)

@Serializable
class RouteWithInferredEnum {
    val inferred = UnkeptEnum.A
}

class UnserializableWithEnum(val e: UnkeptEnum)

@SuppressLint("MissingSerializableAnnotation")
class SuppressedMissingSer

@Suppress("MissingKeepAnnotation")
enum class SuppressedEnum { ONE }

@Serializable
data class RouteWithSuppressedEnum(val e: SuppressedEnum)

fun testStartDestination(
    navController: NavController,
    builder: NavGraphBuilder,
    graph: NavGraph,
    provider: NavigatorProvider
) {
    // WrongStartDestinationType: class with companion passed as bare name
    navController.createGraph(startDestination = RouteWithCompanion) {}
    navController.createGraph(startDestination = RouteWithNamedCompanion) {}
    builder.navigation<ValidRoute>(startDestination = RouteWithCompanion) {}
    graph.setStartDestination(startDestRoute = RouteWithCompanion)

    // Valid start destinations (should NOT report WrongStartDestinationType)
    navController.createGraph(startDestination = ValidRoute(1)) {}
    navController.createGraph(startDestination = ValidRoute::class) {}
    navController.createGraph(startDestination = ValidObjectRoute) {}
    val instance = ValidRoute(2)
    navController.createGraph(startDestination = instance) {}
    navController.createGraph(startDestination = "string_route") {}

    // Suppressed WrongStartDestinationType
    @SuppressLint("WrongStartDestinationType")
    navController.createGraph(startDestination = RouteWithCompanion) {}

    // Provider navigation with KClass route
    provider.navigation(startDestination = ValidObjectRoute, route = MissingSerObject::class) {}
}

fun testNavigate(navController: NavController) {
    // WrongNavigateRouteType: KClass literal and class-with-companion reference
    navController.navigate(ValidRoute::class)
    navController.navigate(route = RouteWithCompanion)
    navController.navigate(route = RouteWithNamedCompanion)

    // Valid navigate calls (should NOT report)
    navController.navigate(ValidRoute(1))
    navController.navigate(ValidObjectRoute)
    navController.navigate("home")
    val r = ValidRoute(2)
    navController.navigate(r)

    // Suppressed
    @SuppressLint("WrongNavigateRouteType")
    navController.navigate(ValidRoute::class)
}

fun testMissingAnnotations(
    builder: NavGraphBuilder,
    provider: NavigatorProvider,
    actNav: ActivityNavigator,
    nav: Navigator<out androidx.navigation.NavDestination>
) {
    // MissingSerializableAnnotation via navigation<T>, navDeepLink<T>, activity<T>, builders
    builder.navigation<MissingSerClass>(startDestination = ValidObjectRoute) {}
    navDeepLink<MissingSerClass>(basePath = "https://example.com")
    builder.activity<MissingSerClass> {}
    builder.navigation<RouteInterface>(startDestination = ValidObjectRoute) {} // interface: NOT reported!
    builder.navigation<SuppressedMissingSer>(startDestination = ValidObjectRoute) {} // suppressed!

    // Valid @Serializable
    builder.navigation<ValidRoute>(startDestination = ValidObjectRoute) {}
    navDeepLink<ValidRoute>(basePath = "https://example.com")

    // MissingKeepAnnotation via enum fields
    builder.navigation<RouteWithEnums>(startDestination = ValidObjectRoute) {}
    builder.navigation<RouteWithInferredEnum>(startDestination = ValidObjectRoute) {}
    builder.navigation<RouteWithSuppressedEnum>(startDestination = ValidObjectRoute) {}

    // Constructors
    NavGraphBuilder(provider, ValidObjectRoute, MissingSerClass::class, emptyMap())
    NavDestinationBuilder(nav, MissingSerClass::class, emptyMap())
    ActivityNavigatorDestinationBuilder(actNav, MissingSerClass::class, emptyMap())
}
