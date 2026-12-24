pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
    }
}
rootProject.name = "venek"

// Knihovna i každá appka je složka s build.gradle.kts, nic se sem nepřipisuje.
rootDir.listFiles()
    .orEmpty()
    .filter { it.isDirectory && it.resolve("build.gradle.kts").exists() }
    .forEach { include(":${it.name}") }
