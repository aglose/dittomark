plugins {
    alias(libs.plugins.android.application)
}

android {
    namespace = "test.pkg"
    compileSdk = 37
    defaultConfig {
        minSdk = 24
        targetSdk = 36
    }
    lint {
        checkOnly += "UseTomlInstead"
        abortOnError = false
        xmlReport = true
    }
}

fun platformName(): String = System.getProperty("os.name")
fun constantGroup() = "org.example"
fun blockGroup(): String {
    return "org.example"
}

val custom by configurations.creating
val other by configurations.creating

val whenElse = when {
    else -> "org.example"
}
val whenTrue = when {
    true -> "org.example"
    else -> "org.other"
}
val ifConst = if (true) "org.example" else "org.other"
val runConst = run { "org.example" }
val lazyName by lazy { platformName() }
var mutable = platformName()
val upper = "org.example".uppercase()
val elvisName = System.getenv("G") ?: platformName()

dependencies {
    custom("${constantGroup()}:a")
    custom("${blockGroup()}:b")
    custom("${whenElse}:c")
    custom("${whenTrue}:d")
    custom("${ifConst}:e")
    custom("${runConst}:f")
    custom("${lazyName}:g")
    custom("${mutable}:h")
    custom("${upper}:i")
    custom("${elvisName}:j")
    custom("$mutable:k")
    custom("${platformName()}:l@aar")
    custom("${platformName()}:m:")
    custom("${platformName()}:n:1.0")
    custom("${platformName()}:o:1.0:classifier")
    custom("""${platformName()}:p""")
    custom("${platformName()}" + ":q")
    custom(("${platformName()}:r"))
    custom("${platformName()}:s") { isTransitive = false }
    custom(testFixtures("${platformName()}:t"))
    custom(enforcedPlatform("${platformName()}:u"))
    //noinspection UseTomlInstead
    custom("${platformName()}:v")
    other("${platformName()}:w")
    "custom"("${platformName()}:x")
    run {
        custom("${platformName()}:y")
    }
    if (true) custom("${platformName()}:z")
    custom("${System.getenv("G")}:aa")
    custom("${project.name}:bb")
    custom("${rootProject.name.uppercase()}:cc")
    custom("${providers.gradleProperty("g").getOrElse("x")}:dd")
}

configurations.named("custom") {
    dependencies.add(project.dependencies.create("org.example:direct:1.0"))
}

subprojects {
    dependencies {
        "implementation"("${platformName()}:sub")
    }
}
