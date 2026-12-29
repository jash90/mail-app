// The UIKit side of the app: it gives winit's window a scene and lays the web
// view with the body of a mail over it. The Rust side, with the same functions,
// is crates/mail-app/src/ios.rs. Everything here runs on the main thread.

#import <CoreText/CoreText.h>
#import <UIKit/UIKit.h>
#import <WebKit/WebKit.h>
#import <objc/runtime.h>

// Implemented in Rust.
extern void mail_back(void);
extern bool mail_can_go_back(void);
extern void mail_link(const char *url);
extern void mail_repaint(void);
extern bool mail_wants_frame(void);

static UIWindow *mailWindow;
static UIEdgeInsets (*insetsOfWindow)(id, SEL);

static UIEdgeInsets noInsets(id window, SEL name) {
    return UIEdgeInsetsZero;
}

// winit 0.30 calls the safe area the inner size of its window, and egui-wgpu
// 0.37 makes the surface that small. UIKit then stretches it over the whole
// window, for which egui has made the layout. Without insets both agree, and
// egui gets the real ones from mail_insets.
static void hideInsets(Class winitWindow) {
    SEL name = @selector(safeAreaInsets);
    Method method = class_getInstanceMethod(winitWindow, name);
    insetsOfWindow = (UIEdgeInsets (*)(id, SEL))method_getImplementation(method);
    class_addMethod(winitWindow, name, (IMP)noInsets, method_getTypeEncoding(method));
}

// winit learns that egui wants a frame only in the default mode of the run
// loop. While a page scrolls, up to the end of its momentum, UIKit runs the
// loop in another mode, and egui would answer to touches but not move.
static void drawWhileScrolling(void) {
    NSTimer *timer = [NSTimer timerWithTimeInterval:1.0 / 60
                                            repeats:YES
                                              block:^(NSTimer *timer) {
        if (mail_wants_frame()) [mailWindow.rootViewController.view setNeedsDisplay];
    }];
    [NSRunLoop.mainRunLoop addTimer:timer forMode:UITrackingRunLoopMode];
}

// The address of every page. With the usual one, about:blank, WebKit follows a
// link that has an empty address without asking, and the page is gone.
static NSString *const pageAddress = @"mail-page:/";

// The page with the messages of the open thread, and the swipe that closes it.
@interface MailPage : NSObject <WKNavigationDelegate, UIGestureRecognizerDelegate>
@property(nonatomic, readonly) WKWebView *view;
@end

static MailPage *page;

@implementation MailPage {
    NSString *_html;
    BOOL _isLost;
    NSDate *_revivedAt;
}

- (instancetype)init {
    self = [super init];
    WKWebViewConfiguration *configuration = [WKWebViewConfiguration new];
    configuration.defaultWebpagePreferences.allowsContentJavaScript = NO;
    configuration.websiteDataStore = WKWebsiteDataStore.nonPersistentDataStore;
    configuration.mediaTypesRequiringUserActionForPlayback = WKAudiovisualMediaTypeAll;
    _view = [[WKWebView alloc] initWithFrame:CGRectZero configuration:configuration];
    _view.navigationDelegate = self;
    _view.allowsLinkPreview = NO;
    _view.opaque = NO;
    _view.backgroundColor = UIColor.blackColor;
    _view.underPageBackgroundColor = UIColor.blackColor;
    _view.scrollView.backgroundColor = UIColor.blackColor;
    _view.scrollView.contentInsetAdjustmentBehavior = UIScrollViewContentInsetAdjustmentNever;
    _view.hidden = YES;
    // Beside the view of winit, not in it: there AccessKit would hide the mail
    // from screen readers.
    [mailWindow addSubview:_view];
    // Starts the process of the page, which the first mail would wait for.
    [self load:@""];

    // On the window itself it would take the edges of portrait for its own, and
    // in landscape the left one would never count.
    for (UIView *view in @[ mailWindow.rootViewController.view, _view ]) {
        UIScreenEdgePanGestureRecognizer *swipe =
            [[UIScreenEdgePanGestureRecognizer alloc] initWithTarget:self action:@selector(swipe:)];
        swipe.edges = UIRectEdgeLeft;
        swipe.delegate = self;
        [view addGestureRecognizer:swipe];
    }

    [NSNotificationCenter.defaultCenter addObserver:self
                                           selector:@selector(revive)
                                               name:UIApplicationDidBecomeActiveNotification
                                             object:nil];
    return self;
}

- (void)load:(NSString *)html {
    _html = html;
    _isLost = NO;
    [_view loadHTMLString:html baseURL:[NSURL URLWithString:pageAddress]];
}

- (void)place:(CGRect)frame {
    _view.frame = frame;
    _view.hidden = NO;
}

- (void)hide {
    [_view endEditing:YES];
    // A hidden page scrolls on to the end of its momentum. Stopped beyond an
    // edge, it would stay there.
    UIScrollView *scroll = _view.scrollView;
    CGFloat lowest = MAX(0, scroll.contentSize.height - scroll.bounds.size.height);
    CGPoint offset = scroll.contentOffset;
    offset.y = MIN(MAX(0, offset.y), lowest);
    [scroll setContentOffset:offset animated:NO];
    _view.hidden = YES;
}

- (void)webView:(WKWebView *)view
    decidePolicyForNavigationAction:(WKNavigationAction *)action
                    decisionHandler:(void (^)(WKNavigationActionPolicy))decide {
    NSString *url = action.request.URL.absoluteString;
    BOOL isAllowed;
    if (action.navigationType == WKNavigationTypeLinkActivated) {
        BOOL isJump = [url hasPrefix:[pageAddress stringByAppendingString:@"#"]];
        if (url && !isJump) mail_link(url.UTF8String);
        isAllowed = isJump;
    } else {
        isAllowed = [url isEqualToString:pageAddress];
    }
    decide(isAllowed ? WKNavigationActionPolicyAllow : WKNavigationActionPolicyCancel);
}

- (void)webViewWebContentProcessDidTerminate:(WKWebView *)view {
    _isLost = YES;
    [self revive];
}

// The system takes the process of a page when memory runs out, most of all from
// an app in the background, where a new one would not last either.
- (void)revive {
    if (!_isLost || UIApplication.sharedApplication.applicationState == UIApplicationStateBackground) return;
    _isLost = NO;
    // A page that kills its process at once is not loaded for ever.
    BOOL isTooSoon = _revivedAt && -_revivedAt.timeIntervalSinceNow < 10;
    if (!_html.length || isTooSoon) return;
    _revivedAt = NSDate.date;
    [self load:_html];
}

- (BOOL)gestureRecognizerShouldBegin:(UIGestureRecognizer *)swipe {
    return mail_can_go_back();
}

- (void)swipe:(UIScreenEdgePanGestureRecognizer *)swipe {
    if (swipe.state != UIGestureRecognizerStateEnded) return;
    // Far or fast enough to leave the finger past the middle.
    CGFloat end = [swipe locationInView:mailWindow].x + [swipe velocityInView:mailWindow].x / 4;
    if (end > mailWindow.bounds.size.width / 2) mail_back();
}

@end

@interface MailScene : UIResponder <UIWindowSceneDelegate>
@end

@implementation MailScene {
    UIWindowScene *_scene;
}

- (void)scene:(UIScene *)scene
    willConnectToSession:(UISceneSession *)session
                 options:(UISceneConnectionOptions *)options {
    _scene = (UIWindowScene *)scene;
    if (mailWindow) {
        // The system had dropped the scene of the app in the background. The
        // window has outlived it.
        [self showWindow];
        [mailWindow bringSubviewToFront:page.view];
        return;
    }
    [NSNotificationCenter.defaultCenter addObserver:self
                                           selector:@selector(windowAppeared:)
                                               name:UIWindowDidBecomeVisibleNotification
                                             object:nil];
}

// winit creates its window once the app is active, and in no scene, where
// nobody would see it. eframe makes the surface right after this.
- (void)windowAppeared:(NSNotification *)note {
    UIWindow *window = note.object;
    if (mailWindow || ![window isKindOfClass:NSClassFromString(@"WinitUIWindow")]) return;
    mailWindow = window;
    hideInsets(window.class);
    [self showWindow];
    drawWhileScrolling();
    [NSNotificationCenter.defaultCenter addObserverForName:UIKeyboardWillChangeFrameNotification
                                                    object:nil
                                                     queue:nil
                                                usingBlock:^(NSNotification *keyboard) {
        mail_repaint();
    }];
}

- (void)showWindow {
    mailWindow.windowScene = _scene;
    mailWindow.frame = _scene.coordinateSpace.bounds;
    // A window that came into its scene later keeps the insets of portrait
    // when it turns, until it gets its content anew.
    UIViewController *content = mailWindow.rootViewController;
    mailWindow.rootViewController = nil;
    mailWindow.rootViewController = content;
    [mailWindow makeKeyAndVisible];
}

@end

static NSString *string(const char *text, size_t length) {
    return [[NSString alloc] initWithBytes:text length:length encoding:NSUTF8StringEncoding];
}

void mail_page_open(void) {
    page = [MailPage new];
}

void mail_page_load(const char *html, size_t length) {
    [page load:string(html, length)];
}

void mail_page_place(double x, double y, double width, double height) {
    [page place:CGRectMake(x, y, width, height)];
}

void mail_page_hide(void) {
    [page hide];
}

void mail_open_url(const char *text, size_t length) {
    NSURL *url = [NSURL URLWithString:string(text, length)];
    if (url) [UIApplication.sharedApplication openURL:url options:@{} completionHandler:nil];
}

// What covers the window, keyboard included: top, left, bottom, right.
void mail_insets(float sides[4]) {
    UIEdgeInsets insets = insetsOfWindow(mailWindow, @selector(safeAreaInsets));
    CGRect keyboard = mailWindow.rootViewController.view.keyboardLayoutGuide.layoutFrame;
    sides[0] = insets.top;
    sides[1] = insets.left;
    sides[2] = MAX(insets.bottom, keyboard.size.height);
    sides[3] = insets.right;
}

// Paints one emoji into a square of RGBA and returns how far the next sign is,
// in pixels, or 0 when the system has no picture for it. `left` and `base` tell
// where in the square, from its top left corner, the sign has its origin.
double mail_emoji(const char *text, size_t length, double size, double left, double base,
                  uint8_t *pixels, size_t side) {
    // In points, because the system draws the pictures of small text larger.
    CGFloat scale = mailWindow.screen.scale;
    UIFont *font = [UIFont fontWithName:@"AppleColorEmoji" size:size / scale];
    NSString *emoji = string(text, length);
    if (!font || !emoji) return 0;
    NSAttributedString *sign = [[NSAttributedString alloc] initWithString:emoji
                                                               attributes:@{NSFontAttributeName : font}];
    CTLineRef line = CTLineCreateWithAttributedString((__bridge CFAttributedStringRef)sign);
    // A sign that the font lacks comes from another one, and several signs that
    // it cannot join come apart.
    CTRunRef run = (__bridge CTRunRef)((__bridge NSArray *)CTLineGetGlyphRuns(line)).firstObject;
    UIFont *used = ((__bridge NSDictionary *)CTRunGetAttributes(run))[NSFontAttributeName];
    double advance = 0;
    if (CTLineGetGlyphCount(line) == 1 && [used.fontName isEqualToString:font.fontName]) {
        CGColorSpaceRef colors = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
        CGContextRef square = CGBitmapContextCreate(pixels, side, side, 8, side * 4, colors,
                                                    (CGBitmapInfo)kCGImageAlphaPremultipliedLast);
        CGContextScaleCTM(square, scale, scale);
        CGContextSetTextPosition(square, left / scale, (side - base) / scale);
        CTLineDraw(line, square);
        CGContextRelease(square);
        CGColorSpaceRelease(colors);
        advance = CTLineGetTypographicBounds(line, NULL, NULL, NULL) * scale;
    }
    CFRelease(line);
    return advance;
}

const char *mail_data_dir(void) {
    static NSURL *folder;
    NSFileManager *files = NSFileManager.defaultManager;
    NSURL *support = [files URLsForDirectory:NSApplicationSupportDirectory
                                   inDomains:NSUserDomainMask].firstObject;
    folder = [support URLByAppendingPathComponent:@"Mail" isDirectory:YES];
    [files createDirectoryAtURL:folder withIntermediateDirectories:YES attributes:nil error:nil];
    // A model is large and can be downloaded again.
    [folder setResourceValue:@YES forKey:NSURLIsExcludedFromBackupKey error:nil];
    return folder.fileSystemRepresentation;
}

void mail_log(const char *text, size_t length) {
    NSLog(@"%@", string(text, length));
}
