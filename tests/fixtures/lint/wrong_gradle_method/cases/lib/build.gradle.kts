plugins {
    id("com.android.library")
}

// The import is spelled here: com.google.firebase.appdistribution.gradle.firebaseAppDistribution
fun firebaseAppDistribution(block: () -> Unit) = block()

android {
    namespace = "test.lib"
    compileSdk = 36
    buildTypes {
        release {
            dependencies { }
            firebaseAppDistribution { }
        }
    }
}
