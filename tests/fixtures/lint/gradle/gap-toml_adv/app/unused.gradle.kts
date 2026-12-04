fun platformName(): String = System.getProperty("os.name")

dependencies {
    "custom"("${platformName()}:unused")
    implementation("${platformName()}:unused")
}
