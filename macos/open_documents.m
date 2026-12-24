#import <AppKit/AppKit.h>
#import <Carbon/Carbon.h>

extern void json_open_document(const char *path);

@interface JSONDocumentReceiver : NSObject
@end

@implementation JSONDocumentReceiver
- (void)willFinishLaunching:(NSNotification *)notification {
    [[NSAppleEventManager sharedAppleEventManager] setEventHandler:self
        andSelector:@selector(openDocuments:reply:)
        forEventClass:kCoreEventClass andEventID:kAEOpenDocuments];
}

- (void)openDocuments:(NSAppleEventDescriptor *)event reply:(NSAppleEventDescriptor *)reply {
    NSAppleEventDescriptor *files = [event paramDescriptorForKeyword:keyDirectObject];
    for (NSInteger i = 1; i <= files.numberOfItems; i++) {
        NSURL *url = [[files descriptorAtIndex:i] coerceToDescriptorType:typeFileURL].fileURLValue;
        if (url.isFileURL && url.fileSystemRepresentation) {
            json_open_document(url.fileSystemRepresentation);
        }
    }
}
@end

void json_register_document_receiver(void) {
    static JSONDocumentReceiver *receiver;
    receiver = [JSONDocumentReceiver new];
    [[NSNotificationCenter defaultCenter] addObserver:receiver selector:@selector(willFinishLaunching:)
        name:NSApplicationWillFinishLaunchingNotification object:nil];
}

char *json_choose_destination(void) {
    NSSavePanel *panel = [NSSavePanel savePanel];
    panel.allowedFileTypes = @[@"json"];
    panel.canCreateDirectories = YES;
    panel.nameFieldStringValue = @"未命名.json";
    if ([panel runModal] != NSModalResponseOK) return NULL;
    return strdup(panel.URL.fileSystemRepresentation);
}

char *json_write_document(const char *path, const void *bytes, size_t length) {
    NSURL *url = [NSURL fileURLWithFileSystemRepresentation:path isDirectory:NO relativeToURL:nil];
    NSData *data = [NSData dataWithBytesNoCopy:(void *)bytes length:length freeWhenDone:NO];
    NSError *error = nil;
    if ([data writeToURL:url options:NSDataWritingAtomic error:&error]) return NULL;
    return strdup(error.localizedDescription.UTF8String ?: "写入文件失败");
}
