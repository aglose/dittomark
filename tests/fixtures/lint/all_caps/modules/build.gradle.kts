// Marks this directory as a Gradle module, which is how lintel tells modules apart: the case's
// root is the app, `lib` the library its project.properties names.
// lint's command line refuses Gradle projects: to regenerate expected.xml, move both
// build.gradle.kts files away, run lint in the case's root, then put the files back.
