plugins {
    id("com.android.application")
}

fun firebaseAppDistribution(block: () -> Unit) = block()

android {
    namespace = "test.app"
    compileSdk = 36
    flavorDimensions += "tier"
    productFlavors {
        create("free") {
            dimension = "tier"
            dependencies { }
        }
        create("paid") {
            dimension = "tier"
        }
    }
    buildTypes {
        release {
            dependencies { }
            firebaseAppDistribution { }
        }
        getByName("debug") {
            dependencies { }
        }
        val name = "debug"
        getByName(name) {
            dependencies { }
        }
        dependencies { }
    }
    buildTypes.getByName("release") {
        dependencies { }
    }
}

android.buildTypes {
    named("release") {
        dependencies { }
    }
}

dependencies { }
