/**
 * Launch checks are on by default and can be turned off. The menu check works
 * regardless, so a false result here only suppresses the launch request.
 */
export function shouldCheckForUpdatesOnLaunch(settings: {
  checkForUpdatesOnLaunch?: boolean;
}): boolean {
  return settings.checkForUpdatesOnLaunch === true;
}
