/* SPDX-License-Identifier: LGPL-2.1-or-later */
/* One volatile enrollment and two comparisons. No fprintd or serialization. */
#include <stdio.h>
#include <sys/prctl.h>
#include <fprint.h>

static void
progress (FpDevice *device, gint stages, FpPrint *sample, gpointer data, GError *error)
{
  (void) sample;
  (void) data;
  g_print ("%s %d/%d — lift completely\n", error ? "RETRY" : "STAGE",
           stages, fp_device_get_nr_enroll_stages (device));
}

static gboolean
compare (FpDevice *device, FpPrint *enrolled, const char *finger, gboolean expected)
{
  g_autoptr(GError) error = NULL;
  gboolean match = FALSE;
  char line[16];
  g_print ("Lift fully. Press Enter when ready for %s or type STOP to quit.\n", finger);
  if (!fgets (line, sizeof line, stdin) || line[0] != '\n')
    return FALSE;
  g_print ("VERIFY_READY — touch once with %s\n", finger);
  if (!fp_device_verify_sync (device, enrolled, NULL, NULL, NULL, &match, NULL, &error))
    {
      g_printerr ("VERIFY_ERROR code=%d\n", error ? error->code : -1);
      return FALSE;
    }
  g_print ("VERIFY %s match=%s\n", finger, match ? "true" : "false");
  if (match && !expected)
    g_printerr ("UNEXPECTED_MATCH — stop testing\n");
  return match == expected;
}

int
main (void)
{
  setvbuf (stdout, NULL, _IOLBF, 0);
  if (prctl (PR_SET_DUMPABLE, 0) != 0)
    return 1;
  g_setenv ("FP_DRIVERS_ALLOWLIST", "fpc1022", TRUE);
  g_autoptr(FpContext) context = fp_context_new ();
  GPtrArray *devices = fp_context_get_devices (context);
  if (devices->len != 1)
    {
      g_printerr ("EXPECTED_ONE_DEVICE count=%u\n", devices->len);
      return 1;
    }
  FpDevice *device = g_ptr_array_index (devices, 0);
  if (g_strcmp0 (fp_device_get_driver (device), "fpc1022") ||
      fp_device_get_nr_enroll_stages (device) != 5 ||
      fp_device_has_feature (device, FP_DEVICE_FEATURE_STORAGE))
    {
      g_printerr ("UNEXPECTED_DEVICE\n");
      return 1;
    }
  g_autoptr(GError) error = NULL;
  if (!fp_device_open_sync (device, NULL, &error))
    {
      g_printerr ("OPEN_ERROR code=%d\n", error ? error->code : -1);
      return 1;
    }
  g_print ("OPEN_OK\nENROLL_READY — RIGHT INDEX only, five touches, lift between stages\n");
  FpPrint *blank = fp_print_new (device);
  fp_print_set_finger (blank, FP_FINGER_RIGHT_INDEX);
  /* libfprint consumes the floating reference. */
  g_autoptr(FpPrint) enrolled =
    fp_device_enroll_sync (device, blank, NULL, progress, NULL, &error);
  gboolean ok = FALSE;
  if (!enrolled || fp_print_get_device_stored (enrolled))
    g_printerr ("ENROLL_ERROR code=%d\n", error ? error->code : -1);
  else
    {
      g_print ("ENROLL_OK\n");
      ok = compare (device, enrolled, "RIGHT INDEX", TRUE) &&
           compare (device, enrolled, "LEFT INDEX", FALSE);
    }
  g_clear_error (&error);
  if (!fp_device_close_sync (device, NULL, &error))
    {
      g_printerr ("CLOSE_ERROR\n");
      return 1;
    }
  g_print ("CLOSE_OK\n%s\n", ok ? "SESSION_OK" : "SESSION_STOPPED");
  return ok ? 0 : 1;
}
