// :tools — pure Kotlin/JVM module (no Android, no Robolectric). TOOLS-T01.
// To enable: add  include(":tools")  to the root settings.gradle.kts (see docs/TOOLS-T01-HANDOFF.md).
plugins {
    kotlin("jvm")   // version comes from the root project's plugin configuration; see handoff notes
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
