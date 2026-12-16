// :tools — pure Kotlin/JVM module (no Android, no Robolectric). TOOLS-T01.
// Registered in the root settings.gradle.kts; kept Android- and Robolectric-free.
plugins {
    alias(libs.plugins.kotlin.jvm)
}

// Repositories are intentionally NOT declared here: the root settings/dependencyResolutionManagement owns them.

dependencies {
    testImplementation(kotlin("test"))   // resolves kotlin-test-junit (JUnit 4) when tests run with useJUnit()
}

sourceSets {
    main {
        // registry/ holds the JSON schema (schema/), the real registry (descriptors/) and planned-tool examples (examples/)
        resources.srcDir("registry")
    }
}

tasks.test {
    useJUnit()
}
