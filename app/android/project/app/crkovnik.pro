# WorkManager svojo bazo ustvari po imenu razreda, zato konstruktorja ne sme zmanjkati.
-keep class * extends androidx.room.RoomDatabase { <init>(); }
-keep class * extends androidx.work.ListenableWorker {
  <init>(android.content.Context, androidx.work.WorkerParameters);
}
