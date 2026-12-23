package com.ricemath.stability;

import java.util.Locale;

/** Platform names of the jar layout {@code native/<os>-<arch>/<file>}. */
final class Platform {
    private Platform() {}

    /**
     * Returns the platform name, for example {@code linux-x86_64}.
     *
     * @param osName the value of the os.name property
     * @param osArch the value of the os.arch property
     * @return the name, with the raw values when the platform is not known
     */
    static String name(String osName, String osArch) {
        String os = osName.toLowerCase(Locale.ROOT);
        if (os.startsWith("linux")) os = "linux";
        else if (os.startsWith("mac") || os.startsWith("darwin")) os = "macos";
        else if (os.startsWith("windows")) os = "windows";
        else os = os.replace(' ', '-');
        String arch = osArch.toLowerCase(Locale.ROOT);
        if (arch.equals("amd64") || arch.equals("x86_64") || arch.equals("x64")) arch = "x86_64";
        else if (arch.equals("aarch64") || arch.equals("arm64")) arch = "aarch64";
        return os + "-" + arch;
    }

    /**
     * Returns the jar entry of the library of a platform.
     *
     * @param platform the platform name
     * @param file the library file name
     * @return the absolute resource name
     */
    static String resource(String platform, String file) {
        return "/native/" + platform + "/" + file;
    }

    /**
     * Returns the error text for a platform that the jar does not hold.
     *
     * @param platform the platform name
     * @param file the library file name
     * @return a text that names the platform and the property of the loader
     */
    static String missing(String platform, String file) {
        return "Cannot load " + file + " for platform " + platform
            + ": the jar holds no native/" + platform + "/" + file
            + "; set -Dricemath.stability.lib=/path/" + file
            + " or RICEMATH_STABILITY_LIB, or install it on java.library.path";
    }
}
