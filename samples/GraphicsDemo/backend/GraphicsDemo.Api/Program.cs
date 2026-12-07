using CodeBrix.WebPlatform.Backend;
using GraphicsDemo.Assets;
using Microsoft.AspNetCore.Builder;
using Microsoft.Extensions.DependencyInjection;

namespace GraphicsDemo.Api;

/// <summary>The one backend of the GraphicsDemo sample: the host of its two frontend applications (built into frontend-built/) and of the developer's own page at the site root (wwwroot/), the models and environments API (api/models, api/environments) of the "graphics" application (the "animation" application's live-pickup scene reads the models too), and the fonts (api/fonts), pictures (api/pictures), captions (api/captions), SVG documents (api/svg-documents) and Lottie animations (api/lottie) of the "animation" application.</summary>
public partial class Program
{
    /// <summary>
    /// The Content-Security-Policy every answer carries. Scripts, styles and connections come
    /// from this site only; <c>'wasm-unsafe-eval'</c> is what lets a browser compile
    /// WebAssembly. WebGPU needs nothing more: the frontends draw through the browser's WebGPU
    /// API from their own WebAssembly, with no script of their own.
    /// </summary>
    public const string ContentSecurityPolicy =
        "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' data:; "
        + "connect-src 'self'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";

    /// <summary>Starts the backend.</summary>
    /// <param name="args">Command-line arguments.</param>
    public static void Main(string[] args)
    {
        var builder = WebApplication.CreateBuilder(args);
        builder.Services.AddControllers();
        // The models (GraphicsDemo.Assets): one library for the backend, which serves the model
        // files unchanged (the browser's glTF loader reads them) and writes the blobs of the two
        // models built in code on first use; each is read or written once and kept.
        builder.Services.AddSingleton<ModelLibrary>();
        // The environment panoramas (Radiance .hdr files, served unchanged).
        builder.Services.AddSingleton<EnvironmentLibrary>();
        // The fonts of the "animation" application (TrueType files, served unchanged).
        builder.Services.AddSingleton<FontLibrary>();
        // The pictures of the "animation" application (decoded on the backend, served as pixels).
        builder.Services.AddSingleton<PictureLibrary>();
        // The caption files of the "animation" application (SRT text, served unchanged).
        builder.Services.AddSingleton<CaptionLibrary>();
        // The SVG documents of the "animation" application (SVG text, served unchanged).
        builder.Services.AddSingleton<SvgDocumentLibrary>();
        // The Lottie animations of the "animation" application (Lottie JSON, served unchanged).
        builder.Services.AddSingleton<LottieLibrary>();
        // The platform's backend library, first call: the standard error bodies for requests
        // that cannot be read, and the options of everything the second call sets up.
        // CompressResponses: the model files and blobs, the panoramas, the fonts, the pictures, the
        // caption files, the SVG documents and the Lottie files ([WireFile] actions) are public
        // assets that hold no user's data, so they are compressed as they are sent (the kinds in
        // PlatformBackendOptions.CompressedFileTypes, glTF and .glb among them; PNG and JPEG are not).
        builder.Services.AddPlatformBackend(options =>
        {
            options.ContentSecurityPolicy = ContentSecurityPolicy;
            options.CompressResponses = ResponseCompression.FileAnswers;
        });
        var app = builder.Build();

        // Second call: the security headers, the request-marker check, and the frontend
        // applications. It reads the manifest the frontend build wrote into frontend-built/ (in
        // this project's folder, the content root) and serves what was built: "graphics" below
        // /graphics and "animation" below /animation, and the site's notices files the build
        // program writes beside them. Every application has a name, so "/" answers the
        // developer's own wwwroot/index.html (wwwroot/ holds only the developer's own files).
        // This backend lists no application anywhere. The backend's own API goes after this call.
        app.UsePlatformBackend();

        // The controllers: ModelsController (api/models), the scene description, the model files
        // and the two blobs of the "graphics" application; EnvironmentsController
        // (api/environments), the scene's HDR panorama; and for the "animation" application,
        // FontsController (api/fonts), its fonts; PicturesController (api/pictures), its pictures
        // as pixels, PNG and JPEG files; CaptionsController (api/captions), its caption files;
        // SvgDocumentsController (api/svg-documents), its SVG documents; LottieController
        // (api/lottie), its Lottie animations.
        app.UseRouting();
        app.MapControllers();
        app.Run();
    }
}
