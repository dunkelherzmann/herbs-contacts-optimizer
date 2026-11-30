// Quitting on the Mac: ⌘Q, the app menu, the Dock and logging out end the program through
// `terminate:`, which never asks the window. While something is unsaved it is turned into closing
// the window, so the app's own question comes up.
#import <AppKit/AppKit.h>
#import <objc/runtime.h>
#include <stdbool.h>

static bool unsaved = false;

static NSApplicationTerminateReply should_terminate(id __unused self, SEL __unused command, NSApplication *app) {
    if (!unsaved) {
        return NSTerminateNow;
    }
    for (NSWindow *window in app.windows) {
        if (window.styleMask & NSWindowStyleMaskClosable) {
            [window deminiaturize:nil];
            [window makeKeyAndOrderFront:nil];
            [window performClose:nil];
        }
    }
    return NSTerminateCancel;
}

void hco_set_unsaved(bool value) {
    static bool installed = false;
    unsaved = value;
    id delegate = NSApp.delegate;
    if (!installed && delegate) {
        class_addMethod([delegate class], @selector(applicationShouldTerminate:), (IMP)should_terminate, "Q@:@");
        // AppKit looks up what a delegate answers to when it is set.
        NSApp.delegate = nil;
        NSApp.delegate = delegate;
        installed = true;
    }
}
