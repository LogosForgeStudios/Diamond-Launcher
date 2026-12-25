-repackageclasses 'o'
-allowaccessmodification
-optimizationpasses 5
-overloadaggressively
-mergeinterfacesaggressively
-renamesourcefileattribute ''

-keepattributes RuntimeVisibleAnnotations,AnnotationDefault,Signature,InnerClasses,EnclosingMethod

-assumenosideeffects class android.util.Log {
    public static boolean isLoggable(java.lang.String, int);
    public static int v(...);
    public static int d(...);
    public static int i(...);
    public static int w(...);
}

-keep class com.logosforgestudios.diamond.engine.HorizonNativeBridge { *; }
-keep class com.logosforgestudios.diamond.engine.Mc264NativeBridge { *; }
-keepclasseswithmembernames class * {
    native <methods>;
}

-keep class com.logosforgestudios.diamond.MainActivity { *; }
-keep class com.logosforgestudios.diamond.HorizonGameActivity { *; }
-keep class com.logosforgestudios.diamond.Mc264GameActivity { *; }
-keep class com.logosforgestudios.diamond.CrashReportActivity { *; }
-keep class com.logosforgestudios.diamond.crash.CrashReportActivity { *; }
-keep class com.logosforgestudios.diamond.ui.ProfileManagerActivity { *; }
-keep class com.logosforgestudios.diamond.DiamondDocumentsProvider { *; }
-keep class com.logosforgestudios.diamond.storage.DiamondStorageProvider { *; }

-dontwarn kotlinx.coroutines.**
-dontwarn kotlin.**
-dontwarn androidx.**
-dontwarn org.json.**
