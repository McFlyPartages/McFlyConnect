//! WebView2 certificate check of the web session windows.

use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_SERVER_CERTIFICATE_ERROR_ACTION_ALWAYS_ALLOW,
    COREWEBVIEW2_SERVER_CERTIFICATE_ERROR_ACTION_CANCEL, ICoreWebView2_14, ICoreWebView2Controller,
};
use webview2_com::{
    ClearServerCertificateErrorActionsCompletedHandler, ServerCertificateErrorDetectedEventHandler,
    take_pwstr,
};
use windows_core::{HSTRING, Interface, PWSTR};

/// `accept(url, certificate_pem)` decides for each certificate Windows does not trust.
/// With `load`, forgets the earlier decisions of the profile and navigates.
pub fn guard(
    controller: &ICoreWebView2Controller,
    accept: Box<dyn Fn(&str, &str) -> bool>,
    load: Option<&str>,
) -> windows_core::Result<()> {
    // SAFETY: COM calls made on the thread that owns the webview, with live objects and
    // out-pointers to locals.
    unsafe {
        let core = controller.CoreWebView2()?;
        let extended: ICoreWebView2_14 = core.cast()?;
        let handler =
            ServerCertificateErrorDetectedEventHandler::create(Box::new(move |_, arguments| {
                let Some(arguments) = arguments else {
                    return Ok(());
                };
                // Refused first, so that any failure below keeps the certificate refused
                // and never shows the runtime's "continue anyway" page.
                arguments.SetAction(COREWEBVIEW2_SERVER_CERTIFICATE_ERROR_ACTION_CANCEL)?;
                let mut url = PWSTR::null();
                arguments.RequestUri(&mut url)?;
                let url = take_pwstr(url);
                let mut pem = PWSTR::null();
                arguments.ServerCertificate()?.ToPemEncoding(&mut pem)?;
                let pem = take_pwstr(pem);
                if accept(&url, &pem) {
                    arguments
                        .SetAction(COREWEBVIEW2_SERVER_CERTIFICATE_ERROR_ACTION_ALWAYS_ALLOW)?;
                }
                Ok(())
            }));
        let mut token = 0_i64;
        extended.add_ServerCertificateErrorDetected(&handler, &mut token)?;
        if let Some(url) = load {
            // "Always allow" is cached by the profile: a forgotten pin must not survive.
            let cleared =
                ClearServerCertificateErrorActionsCompletedHandler::create(Box::new(|_| Ok(())));
            extended.ClearServerCertificateErrorActions(&cleared)?;
            core.Navigate(&HSTRING::from(url))?;
        }
    }
    Ok(())
}
