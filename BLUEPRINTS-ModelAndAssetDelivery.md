# CodeBrix.WebPlatform.WebGpu Blueprints: Model and asset delivery

These recipes cover how the GraphicsDemo sample gets its models, pictures,
fonts and documents from the backend into the page. On the backend, the assets
live in a library of their own as embedded resources, indexed by name when the
library is made and read once on first use, and the API serves them through
`[WireFile]` actions: model files unchanged without ever forming a file path, a
scene description that says where each model comes from, models and a
morph-target clip built in code and served as model data blobs, fonts by file
name, pictures decoded on the backend into the picture-pixels form or served
as PNG and JPEG files, and a fixed set of text documents. One recipe shows how
a backend library references an add-in package without taking its crate copy.

On the frontend, the graphics application fetches a glTF model and every file
it names through the generated client, loads a model built on the backend from
its blob, keeps what it fetched for the life of the page, and shows a loading
line, a failure message or the scene from one resource. The animation
application fetches everything it needs - models, SVG documents, Lottie files,
fonts and pictures - once before its first scene.

Reach for this file when a scene needs files the page does not compile in, or
when you are deciding where an asset should live and how it reaches the
browser.

This file is one of the CodeBrix.WebPlatform.WebGpu blueprints. The [index](BLUEPRINTS-Index.md)
lists every recipe across all of the blueprint files and explains the
conventions the code blocks follow.

## Recipes in this file

- [Keep the backend's assets in a library of their own as embedded resources](#keep-the-backends-assets-in-a-library-of-their-own-as-embedded-resources)
- [Index embedded files by name when the library is made](#index-embedded-files-by-name-when-the-library-is-made)
- [Read each asset once, on first use, safely from several requests](#read-each-asset-once-on-first-use-safely-from-several-requests)
- [Reference an add-in package from a backend library without its crate copy](#reference-an-add-in-package-from-a-backend-library-without-its-crate-copy)
- [Serve model files unchanged from [WireFile] actions without forming a file path](#serve-model-files-unchanged-from-wirefile-actions-without-forming-a-file-path)
- [Let the backend describe a scene and say where each model comes from](#let-the-backend-describe-a-scene-and-say-where-each-model-comes-from)
- [Build a model in code on the backend and serve it as a model data blob](#build-a-model-in-code-on-the-backend-and-serve-it-as-a-model-data-blob)
- [Build a morph-target model with a weights clip in code](#build-a-morph-target-model-with-a-weights-clip-in-code)
- [Serve fonts by file name so a new font needs no code](#serve-fonts-by-file-name-so-a-new-font-needs-no-code)
- [Decode a picture on the backend and send it in the picture-pixels form](#decode-a-picture-on-the-backend-and-send-it-in-the-picture-pixels-form)
- [Serve a picture as a PNG or JPEG file for the browser to decode](#serve-a-picture-as-a-png-or-jpeg-file-for-the-browser-to-decode)
- [Serve a fixed set of text documents through one action each](#serve-a-fixed-set-of-text-documents-through-one-action-each)
- [Fetch a glTF model and every file it names through the generated client](#fetch-a-gltf-model-and-every-file-it-names-through-the-generated-client)
- [Load a model the backend builds in code from its blob](#load-a-model-the-backend-builds-in-code-from-its-blob)
- [Keep what the page fetched for the life of the page](#keep-what-the-page-fetched-for-the-life-of-the-page)
- [Show a loading line, then a failure message or the GPU scene, from one resource](#show-a-loading-line-then-a-failure-message-or-the-gpu-scene-from-one-resource)
- [Fetch every resource from the backend once before the first scene](#fetch-every-resource-from-the-backend-once-before-the-first-scene)
- [Fetch glTF model files and the files they name from the backend before the page starts](#fetch-gltf-model-files-and-the-files-they-name-from-the-backend-before-the-page-starts)
- [Fetch SVG documents from the backend once and keep them for every scene](#fetch-svg-documents-from-the-backend-once-and-keep-them-for-every-scene)
- [Read Lottie files served by the backend once and keep them by name](#read-lottie-files-served-by-the-backend-once-and-keep-them-by-name)

## Related blueprints

- [BLUEPRINTS-ScenesAndModels.md](BLUEPRINTS-ScenesAndModels.md) - turning the fetched bytes into GPU models and placing them in a scene
- [BLUEPRINTS-ApplicationAndBuild.md](BLUEPRINTS-ApplicationAndBuild.md) - ETags, compression, notices for the asset packs, and the tests of the assets library
- [BLUEPRINTS-Animation-SvgAndLottie.md](BLUEPRINTS-Animation-SvgAndLottie.md) - drawing the SVG and Lottie files these recipes fetch
- [BLUEPRINTS-Animation-PicturesAndSprites.md](BLUEPRINTS-Animation-PicturesAndSprites.md) - drawing the pictures these recipes fetch
- [BLUEPRINTS-NotYetCovered.md](BLUEPRINTS-NotYetCovered.md) - subjects no application in this repository shows yet

---

## The backend's assets library

### Keep the backend's assets in a library of their own as embedded resources

**Also seen in.** every asset kind of this sample (Models/, Environments/, Fonts/, Captions/, SvgDocuments/, Lottie/) uses the same item shape.

**When you want this.** Your frontends draw models, panoramas, fonts, pictures or
documents, and you want those files to stay resources of the backend: served
through the API, versioned with the backend, never copied into a frontend
application. Putting them in a class library of their own, embedded in its
assembly, gives one place that owns the files, a type per asset kind that the
backend registers, and a project the tests can load without starting a web
host.

**The shape.** `GraphicsDemo.Assets` is an ordinary .NET class library. Its
project file embeds each asset folder with a `LogicalName` that is the path below
the project, so the resource name is predictable ("Models/survival-kit/tree.glb").
One library class per asset kind (ModelLibrary, EnvironmentLibrary, FontLibrary,
PictureLibrary, CaptionLibrary, SvgDocumentLibrary, LottieLibrary) reads them.
The backend project references the library and registers each class as a
singleton; the controllers take them by constructor injection.

**Code.**

The embedded-resource items, one per folder, each with its own logical name:

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/GraphicsDemo.Assets.csproj -->
    <!--
      The model files, their shared textures and each pack's licence file, embedded in the assembly. The
      resource name is the path below Models/ (for example "survival-kit/Textures/colormap.png");
      ModelLibrary finds them by that name and the backend serves the model files unchanged (the
      licence files are not served). See THIRD-PARTY-NOTICES.txt at the sample's root. The repository's
      test-side reference converter (tests/CodeBrix.WebPlatform.WebGpu.Graphics.Tests.GltfReference)
      LINKS this Models folder: if it moves, change that link.
    -->
    <EmbeddedResource Include="Models\**\*" LogicalName="Models/%(RecursiveDir)%(Filename)%(Extension)" />
```

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/GraphicsDemo.Assets.csproj -->
    <!--
      The fonts of the "animation" application (TrueType, SIL Open Font License 1.1 - allowed in the sample only,
      never in a package), each pack with its original OFL.txt, embedded the same way: the resource name is the path
      below the project (for example "Fonts/roboto/Roboto-Regular.ttf"); FontLibrary finds every .ttf and .otf file
      there and knows it by its file name in lower case ("roboto-regular.ttf"), and the backend serves them unchanged.
    -->
    <EmbeddedResource Include="Fonts\**\*" LogicalName="Fonts/%(RecursiveDir)%(Filename)%(Extension)" />
```

The backend project takes the library as a project reference:

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/GraphicsDemo.Api.csproj -->
  <ItemGroup>
    <!--
      The sample's assets (GraphicsDemo.Assets, the sample's own project): the model files and the
      two models built in code, the panorama, the fonts, the pictures, the caption file, the SVG
      documents and the Lottie files, which the controllers serve.
    -->
    <ProjectReference Include="..\GraphicsDemo.Assets\GraphicsDemo.Assets.csproj" />
  </ItemGroup>
```

and registers one instance of each library for the whole backend, before the
platform's services call:

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Program.cs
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
```

**Watch for.**
- `LogicalName="Models/%(RecursiveDir)%(Filename)%(Extension)"` is what makes the
  resource name a path. The libraries still normalise `\` to `/` when they read
  the names back, because a Windows build may write the recursive directory with
  backslashes (see "Index embedded files by name when the library is made").
- A pack's licence file sits beside its assets and is embedded with them; the
  library decides what is served, so a licence file is never handed out (see
  [Serve model files unchanged from [WireFile] actions without forming a file path](#serve-model-files-unchanged-from-wirefile-actions-without-forming-a-file-path)).
- The sample's rule, stated in its MAINTAINER-README: models, bitmaps,
  panoramas, fonts, caption files, SVG documents and Lottie files are resources
  of the backend that reach the frontends through API calls; none ships inside a
  frontend application. The libraries themselves take bytes from anywhere.
- PictureLibrary takes ModelLibrary in its constructor (the picture it decodes is
  one of a model pack's files), so the container builds it after ModelLibrary
  with no extra wiring.

**See also.** The platform's AGENT-README, FILE SOURCES, for the other way to
serve a named set of files without a controller of your own.

### Index embedded files by name when the library is made

**Also seen in.** `backend/GraphicsDemo.Assets/FontLibrary.cs` (the same scan, keyed by the lower-case file name), `CaptionLibrary.cs`, `SvgDocumentLibrary.cs`, `LottieLibrary.cs` (the `Read` helper).

**When you want this.** You serve files out of an assembly's manifest resources
and want to look them up by a name the API uses, find out about two files that
would claim the same name at start-up rather than on some later request, and
read resource names the same way on every build machine.

**The shape.** The library's constructor walks
`Assembly.GetManifestResourceNames()` once, normalises separators, keeps only
the names under its own prefix, and records name-to-resource maps. Nothing is
read yet. A duplicate name throws `InvalidOperationException` with a message
that says what to rename. A library that knows its single resource by a
constant path finds it with the same normalisation at read time.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/ModelLibrary.cs
    /// <summary>Finds the embedded model files (nothing is read yet).</summary>
    /// <exception cref="InvalidOperationException">Two embedded models have the same name.</exception>
    public ModelLibrary()
    {
        List<string> names = new List<string>(BuiltModelNames);
        foreach (string resource in assembly.GetManifestResourceNames())
        {
            // The resource name is the path below Models/; '/' on every build machine.
            string path = resource.Replace('\\', '/');
            if (!path.StartsWith(ResourcePrefix, StringComparison.Ordinal)) continue;
            path = path.Substring(ResourcePrefix.Length);
            resources[path] = resource;
            // A model is a .glb or .gltf file directly in its pack's folder; the other files are what models name.
            int slash = path.IndexOf('/');
            string extension = Path.GetExtension(path);
            bool model = extension.Equals(".glb", StringComparison.OrdinalIgnoreCase) || extension.Equals(".gltf", StringComparison.OrdinalIgnoreCase);
            if (slash <= 0 || path.IndexOf('/', slash + 1) >= 0 || !model) continue;
            string name = Path.GetFileNameWithoutExtension(path);
            if (modelFiles.ContainsKey(name) || IsBuilt(name))
            {
                throw new InvalidOperationException("Two models are named '" + name + "' ('" + path + "' and '" + (modelFiles.TryGetValue(name, out string other) ? other : "a model built in code") + "'). Rename one: the library finds models by name.");
            }

            modelFiles[name] = path;
            names.Add(name);
        }

        names.Sort(StringComparer.Ordinal);
        ModelNames = names;
    }
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/EnvironmentLibrary.cs
    private byte[] Read(string path)
    {
        // The resource name is the path with '/' on every build machine; a Windows build may write '\'.
        string resource = Array.Find(assembly.GetManifestResourceNames(), name => name.Replace('\\', '/') == path) ?? path;
        using Stream stream = assembly.GetManifestResourceStream(resource) ?? throw new InvalidOperationException("The embedded resource '" + resource + "' is missing; check the EmbeddedResource items of GraphicsDemo.Assets.csproj.");
        using MemoryStream copy = new MemoryStream();
        stream.CopyTo(copy);
        return copy.ToArray();
    }
```

**Watch for.**
- A model is a `.glb` or `.gltf` file directly in its pack's folder; everything
  else under the prefix (textures, buffers, licence files) is recorded only as a
  resource path, so a model file can name it and it can be served on request.
- The names list is sorted ordinally, so what the library reports (and what an
  error message lists) is stable.
- The missing-resource message names the project file to check
  ("check the EmbeddedResource items of GraphicsDemo.Assets.csproj"), which is
  where the mistake always is.

### Read each asset once, on first use, safely from several requests

**Also seen in.** `backend/GraphicsDemo.Assets/FontLibrary.cs` (`GetFont`), `PictureLibrary.cs` (four `Lazy<T>` fields), `CaptionLibrary.cs`, `LottieLibrary.cs`.

**When you want this.** The backend answers many requests for the same few
files. Reading the manifest stream, hashing the bytes for an ETag, or building a
model on every request is waste; reading everything at start-up slows start-up
for files nobody may ask for.

**The shape.** Each library is a singleton. A file is wrapped in
`Lazy<T>` with `LazyThreadSafetyMode.ExecutionAndPublication`, either in a field
(one known file) or in a `ConcurrentDictionary<string, Lazy<T>>` filled by
`GetOrAdd` (files by name). The first request reads, hashes and keeps; every
later request gets the same object. The bytes are handed out as the shared
array, documented as never to be modified.

**Code.**

A library with one file:

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/EnvironmentLibrary.cs
    private readonly Assembly assembly = typeof(EnvironmentLibrary).Assembly;
    private readonly Lazy<EnvironmentFile> smallCathedral;

    /// <summary>Creates the library (nothing is read yet).</summary>
    public EnvironmentLibrary()
    {
        smallCathedral = new Lazy<EnvironmentFile>(() => new EnvironmentFile(SmallCathedralName, Read(SmallCathedralResource)), LazyThreadSafetyMode.ExecutionAndPublication);
    }

    /// <summary>The Poly Haven "Small Cathedral" panorama, an indoor HDRI with bright windows.</summary>
    public EnvironmentFile SmallCathedral => smallCathedral.Value;
```

Files by name, and a blob built on first use:

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/ModelLibrary.cs
    public ModelFile GetFile(string path)
    {
        if (path == null || !resources.ContainsKey(path) || !ContentTypes.TryGetValue(Path.GetExtension(path), out string contentType)) return null;
        return files.GetOrAdd(path, key => new Lazy<ModelFile>(() => new ModelFile(key, ReadResource(key), contentType), LazyThreadSafetyMode.ExecutionAndPublication)).Value;
    }

    /// <summary>The blob of a model built in code (a set of one), or null for a model file or an unknown name.</summary>
    /// <param name="name">The model name (<see cref="BuiltModelNames" />).</param>
    /// <returns>The blob, or null.</returns>
    public ModelBlob GetModelBlob(string name)
    {
        if (!IsBuilt(name)) return null;
        return blobs.GetOrAdd(name, key => new Lazy<ModelBlob>(() => Write(BuildModelSet(key)), LazyThreadSafetyMode.ExecutionAndPublication)).Value;
    }
```

A fixed set of names, bytes and ETag kept together as a tuple:

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/SvgDocumentLibrary.cs
    private (byte[] Bytes, string ETag) Entry(string name)
    {
        if (name == null || !((IList<string>)Names).Contains(name))
        {
            throw new ArgumentException("'" + name + "' is not one of the sample's SVG documents; use one of SvgDocumentLibrary.Names.", nameof(name));
        }

        return documents.GetOrAdd(name, n => new Lazy<(byte[], string)>(() =>
        {
            byte[] bytes = Read("SvgDocuments/" + n + ".svg");
            return (bytes, "\"" + Convert.ToHexStringLower(SHA256.HashData(bytes)) + "\"");
        })).Value;
    }
```

**Watch for.**
- `GetOrAdd` with a value factory can run the factory more than once under
  contention; wrapping the value in `Lazy<T>` with ExecutionAndPublication is
  what makes the read happen exactly once.
- The arrays are shared by every request: the XML docs on each `Bytes` property
  say "Never modify them".
- The tests check "read once" with `ReferenceEquals`.

**See also.** "Test an asset library: what it serves, what it refuses, and that
it reads once" in BLUEPRINTS-ApplicationAndBuild.md.

### Reference an add-in package from a backend library without its crate copy

**When you want this.** A backend library needs the .NET side of the Graphics or
Animation package (the model data writer, the picture-pixels writer), but not
the Rust crates those packages carry for a build program.

**The shape.** The package reference carries `ExcludeAssets="build;buildTransitive"`.
Without it, the package's build targets would copy its crate archive (and,
through its dependency, the wgpu crates) into the output folder of every project
that references it. Only the library is used.

**Code.**

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/GraphicsDemo.Assets.csproj -->
    <!--
      The model data types and the writer of the model data format (CodeBrix.WebPlatform.WebGpu.Graphics.Models), for
      the two models built in code (the ground and the morph shape), which are served as model data blobs.
      The package also carries the graphics crates for a frontend build program, and its
      buildTransitive targets would copy them (and, through its dependency, the wgpu crates) into the
      output folder of every project that references it. A backend never builds a frontend, so that
      copy is left out here: only the library is used.
    -->
```

```xml
<!-- From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/GraphicsDemo.Assets.csproj -->
    <!--
      The writer of the picture-pixels form (CodeBrix.WebPlatform.WebGpu.Animation.Pictures): decoded pictures for the
      "animation" frontend. Like the Graphics package, only the library is used here (no crate copy).
    -->
```

**Watch for.**
- The build program references the same packages WITHOUT the exclusion: there
  the crate folders are exactly what it needs.
- The backend project itself references only the platform's Backend package and
  the assets library; the add-in packages reach it through the library.

## Serving models, pictures, fonts and documents

### Serve model files unchanged from [WireFile] actions without forming a file path

**When you want this.** Your frontend loads glTF models with the graphics crate's
loader, and a `.glb` file names further files (a shared texture in a
`Textures/` folder) relative to itself. You want the backend to serve exactly
those files, byte for byte, through the generated client, and nothing else - not
a licence file sitting beside them, not anything outside the models.

**The shape.** Two `[WireFile]` GET actions cover the two depths a model's files
live at: `files/{pack}/{file}` and `files/{pack}/{folder}/{file}`. Each path part
must be a plain name; the parts are joined with `/` and looked up among the
embedded resources, so no file system path is ever built from request input.
The library refuses any extension that is not a kind a model is made of, and
gives each answer its content type. A miss is a 404 with the platform's
standard problem body. The generated client gets `model_file_bytes(pack, file)`
and `model_folder_file_bytes(pack, folder, file)`.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Controllers/ModelsController.cs
    /// <summary>
    /// A model file in a pack's folder, served unchanged: api/models/files/&lt;pack&gt;/&lt;file&gt;, such as
    /// api/models/files/survival-kit/tree.glb (model/gltf-binary). The path is looked up among the embedded model files
    /// as it is (no file system path is formed from it); only the kinds a model is made of are served (.glb, .gltf,
    /// .bin, .png, .jpg) - never a pack's licence file.
    /// </summary>
    /// <param name="pack">The pack's folder, such as "survival-kit".</param>
    /// <param name="file">The file's name, such as "tree.glb".</param>
    /// <returns>The file, 304 when the caller's copy is current, or 404 with the standard problem body.</returns>
    [HttpGet("files/{pack}/{file}")]
    [WireFile]
    public IActionResult ModelFile(string pack, string file) => Send(pack, null, file);

    /// <summary>
    /// A file one folder deeper in a pack, served unchanged: api/models/files/&lt;pack&gt;/&lt;folder&gt;/&lt;file&gt;, such
    /// as the colour map the pack's models name, api/models/files/survival-kit/Textures/colormap.png (image/png). The
    /// same rules as <see cref="ModelFile" />.
    /// </summary>
    /// <param name="pack">The pack's folder, such as "survival-kit".</param>
    /// <param name="folder">The folder inside the pack, such as "Textures".</param>
    /// <param name="file">The file's name, such as "colormap.png".</param>
    /// <returns>The file, 304 when the caller's copy is current, or 404 with the standard problem body.</returns>
    [HttpGet("files/{pack}/{folder}/{file}")]
    [WireFile]
    public IActionResult ModelFolderFile(string pack, string folder, string file) => Send(pack, folder, file);

    /// <summary>
    /// Answers with a model file. Each part of the path must be a plain name (no separator, no "." or ".."): the parts
    /// are joined with '/' and looked up among the embedded files, so nothing outside the models can be named. The file
    /// result compares the request's If-None-Match with the file's ETag itself and answers 304 with no body when they
    /// match; the platform compresses the answer for the kinds it compresses (glTF and binary data, not PNG or JPEG).
    /// </summary>
    private IActionResult Send(string pack, string folder, string file)
    {
        Assets.ModelFile found = IsPlainName(pack) && (folder == null || IsPlainName(folder)) && IsPlainName(file)
            ? library.GetFile(folder == null ? pack + "/" + file : pack + "/" + folder + "/" + file)
            : null;
        if (found == null) return new ApiProblemResult(ApiProblems.NotFound("There is no model file '" + string.Join("/", new[] { pack, folder, file }.Where(part => part != null)) + "'. The Viewer scene's description (api/models/scene) names the model files."));
        Response.Headers.CacheControl = BlobCacheControl;
        return File(found.Bytes, found.ContentType, null, new EntityTagHeaderValue(found.ETag));
    }

    private static bool IsPlainName(string part)
        => !string.IsNullOrEmpty(part) && part != "." && part != ".." && part.IndexOfAny(new[] { '/', '\\', ':' }) < 0;
```

The library's allow list of content types, and the lookup it does:

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/ModelLibrary.cs
    /// <summary>The content types of the files a model is made of; a file of any other kind (a licence file) is not served.</summary>
    private static readonly Dictionary<string, string> ContentTypes = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase)
    {
        [".glb"] = "model/gltf-binary",
        [".gltf"] = "model/gltf+json",
        [".bin"] = "application/octet-stream",
        [".png"] = "image/png",
        [".jpg"] = "image/jpeg",
        [".jpeg"] = "image/jpeg",
    };
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/ModelLibrary.cs
    /// <summary>
    /// A file of a model, by its path below Models/ (for example "survival-kit/tree.glb" or
    /// "survival-kit/Textures/colormap.png"), read once and kept; null when there is no such embedded file or it is not
    /// a kind a model is made of (.glb, .gltf, .bin, .png, .jpg, .jpeg - a pack's licence file is not served). The path
    /// is looked up among the embedded files as it is written (case-sensitive, '/' separators); no file system path is
    /// ever formed from it.
    /// </summary>
    /// <param name="path">The file's path below Models/.</param>
    /// <returns>The file, or null.</returns>
    public ModelFile GetFile(string path)
    {
        if (path == null || !resources.ContainsKey(path) || !ContentTypes.TryGetValue(Path.GetExtension(path), out string contentType)) return null;
        return files.GetOrAdd(path, key => new Lazy<ModelFile>(() => new ModelFile(key, ReadResource(key), contentType), LazyThreadSafetyMode.ExecutionAndPublication)).Value;
    }
```

**Watch for.**
- Nothing is converted or decoded for the models on the backend. The graphics
  crate's glTF loader reads the files in the browser; the backend only builds
  the models that have no file (see
  [Build a model in code on the backend and serve it as a model data blob](#build-a-model-in-code-on-the-backend-and-serve-it-as-a-model-data-blob)).
- The lookup is case-sensitive and `/`-separated: "Survival-Kit/tree.glb",
  "survival-kit\\tree.glb" and "survival-kit/../survival-kit/tree.glb" are all
  refused - the tests list exactly these.
- The 404 message points at the scene description, which names the real files.
- Why a `[WireFile]` action and not plain static files (from the sample's
  MAINTAINER-README): the models stay resources of the backend with no copy step
  and no second folder to serve, the frontend fetches them through the generated
  client like every other resource, and the platform compresses the answers by
  content type.

**See also.** [Fetch a glTF model and every file it names through the generated client](#fetch-a-gltf-model-and-every-file-it-names-through-the-generated-client)
for the frontend half; "Compress the backend's file answers when they are
public assets" in BLUEPRINTS-ApplicationAndBuild.md.

### Let the backend describe a scene and say where each model comes from

**Also seen in.** `frontends/graphics/src/page_scene.rs` (the "On the page" scene reads the same description).

**When you want this.** The layout of a 3D scene - which models, where they
stand, how they move, the camera and the light - is data you want to change on
the backend without rebuilding the frontend, and the frontend needs to know, per
model, whether to fetch a file or a blob.

**The shape.** The layout lives in the assets library as plain C# data
(`ViewerSceneLayout`, `ViewerActor`, `ViewerProp`). A JSON action
(`GET api/models/scene`, no `[WireFile]`) maps it onto contract classes marked
`[WireRequired]` in the backend's `Contracts/` folder. Each `SceneModel` carries
an index (what placements and actors refer to), the file path below the models
folder and its pack - both empty for a model built in code. The generated client
gets `models::scene()` returning the generated Rust struct.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Contracts/SceneModel.cs
/// <summary>
/// One model of the scene and where the frontend gets it: a MODEL FILE served unchanged (GET
/// api/models/files/&lt;File&gt;, read in the browser by the graphics crate's glTF loader with <see cref="Pack" /> as the
/// base address of the files it names), or - for a model built in code, which has no file - its model data blob (GET
/// api/models/&lt;Name&gt;.cbmd, read by the graphics crate's blob reader).
/// </summary>
[WireRequired]
public sealed class SceneModel
{
    /// <summary>The model's name, such as "tree" or "ground".</summary>
    public string Name { get; set; }

    /// <summary>The model's index in the scene's list of models (what <see cref="ScenePlacement.ModelIndex" /> and <see cref="SceneActor.ModelIndex" /> name).</summary>
    public int Index { get; set; }

    /// <summary>The model file's path below the models folder, such as "survival-kit/tree.glb"; empty for a model built in code (served as a blob).</summary>
    public string File { get; set; }

    /// <summary>The folder of the model file below the models folder (its pack, such as "survival-kit"): the base address of the textures and buffers the file names; empty for a model built in code.</summary>
    public string Pack { get; set; }
}
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Controllers/ModelsController.cs
    /// <summary>
    /// The Viewer scene: its models (the ground, built in code, first; then the actors' and the props' model files in
    /// the order of their first use), the static placements, the animated actors, the camera and the lighting.
    /// </summary>
    /// <returns>The scene.</returns>
    [HttpGet("scene")]
    public ActionResult<ViewerScene> Scene()
    {
        ViewerScene scene = new ViewerScene();
        Dictionary<string, int> indices = new Dictionary<string, int>(StringComparer.Ordinal);
        List<string> names = new List<string> { GroundModel.Name };
        names.AddRange(ViewerSceneLayout.SceneModels());
        foreach (string name in names)
        {
            indices[name] = scene.Models.Count;
            scene.Models.Add(new SceneModel { Name = name, Index = scene.Models.Count, File = library.FileOf(name) ?? string.Empty, Pack = library.PackOf(name) ?? string.Empty });
        }

        scene.Placements.Add(new ScenePlacement { Model = GroundModel.Name, ModelIndex = indices[GroundModel.Name], Translation = Vector(Vector3.Zero), RotationY = 0f, Scale = 1f });
        foreach (ViewerProp prop in ViewerSceneLayout.Props)
        {
            scene.Placements.Add(new ScenePlacement { Model = prop.Model, ModelIndex = indices[prop.Model], Translation = Vector(prop.Translation), RotationY = prop.RotationY, Scale = prop.Scale });
        }
```

What the build generates for the frontend from that class (generated code,
shown for reading only):

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/generated/models.rs
/// `GraphicsDemo.Api.Contracts.SceneModel`
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneModel {
    pub name: String,
    pub index: i32,
    pub file: String,
    pub pack: String,
}
```

**Watch for.**
- `[WireRequired]` on each contract class makes every property required in the
  generated Rust (plain `String`, `f32`, `Vec<...>`, no `Option`).
- An empty string, not null, marks "no file": the action writes
  `library.FileOf(name) ?? string.Empty`, and the frontend filters on
  `m.file.is_empty()` to tell a blob from a file.
- Models are listed in a fixed order (the ground first, then the actors' and
  the props' models in order of first use), so the indices are stable.
- `System.Numerics.Vector3` is not sent as is: a small `SceneVector` contract
  (X, Y, Z) carries positions, directions and linear colours.
- The scene's layout numbers (`ViewerSceneLayout`) and placement formulas
  (`ViewerActor.WorldAt`) are the sample's content; the frontend has the same
  formulas of the scene time, and the tests pin the backend's side.

### Build a model in code on the backend and serve it as a model data blob

**Also seen in.** `frontends/graphics/src/viewer_scene.rs` and `model_scene.rs` (the frontend reads `models::model_data_bytes(name)` and loads the blob with `GraphicsContext::load_model`, per the MAINTAINER-README); `frontends/animation/src/demo/live_pickup.rs` (the same ground blob).

**When you want this.** A model has no asset file - a ground plane, a shape made
from a formula, geometry computed from your own data - and you want the frontend
to load it exactly like any other model, without writing a glTF exporter.

**The shape.** The Graphics add-in's .NET package carries the model data types
(`ModelDataSet`, `ModelData`, `ModelVertex`, `ModelMeshData`,
`ModelPrimitiveData`, `ModelMaterialData`, `ModelNodeData`, ...) and
`ModelDataWriter`, which writes the one binary blob the graphics crate's reader
takes (".cbmd", magic "CBMD"). A static class per model fills the types; the
library adds it to a set of its own, writes it once on first use and keeps the
bytes with an ETag; a `[WireFile]` action answers `api/models/{name}.cbmd` with
`ModelDataFormat.ContentType`.

**Code.**

```csharp
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/BuiltModels/GroundModel.cs
    /// <summary>Builds the ground.</summary>
    /// <returns>The model data (no textures).</returns>
    public static ModelData Create()
    {
        Vector3[] corners =
        {
            new Vector3(-HalfSize, 0, HalfSize),
            new Vector3(HalfSize, 0, HalfSize),
            new Vector3(HalfSize, 0, -HalfSize),
            new Vector3(-HalfSize, 0, -HalfSize),
        };
        ModelVertex[] vertices = new ModelVertex[corners.Length];
        for (int index = 0; index < corners.Length; index++)
        {
            // No texture coordinates and no tangents (the material has no texture); white vertex colour.
            vertices[index] = new ModelVertex { Position = corners[index], Normal = Vector3.UnitY, Color = Vector4.One };
        }

        ModelPrimitiveData primitive = new ModelPrimitiveData
        {
            Material = 0,
            FirstIndex = 0,
            IndexCount = 6,
            BaseVertex = 0,
            VertexCount = vertices.Length,
            BoundsMin = new Vector3(-HalfSize, 0, -HalfSize),
            BoundsMax = new Vector3(HalfSize, 0, HalfSize),
        };
        ModelData model = new ModelData
        {
            Name = Name,
            Vertices = vertices,
            Indices = new uint[] { 0, 1, 2, 0, 2, 3 },
            IndexFormat = ModelIndexFormat.Uint16,
        };
        model.Meshes.Add(new ModelMeshData { Name = Name, Primitives = { primitive } });
        // glTF colour factors are linear: sRGB (110, 168, 84) ...
        model.Materials.Add(new ModelMaterialData { Index = 0, Name = "grass", BaseColorFactor = new Vector4(Linear(110), Linear(168), Linear(84), 1f), MetallicFactor = 0f, RoughnessFactor = 0.95f });
        model.Nodes.Add(new ModelNodeData { Name = Name, Mesh = 0, InScene = true });
        model.RootNodes.Add(0);
        return model;
    }
```

The library builds a set of one and writes it, recording what the blob holds:

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/ModelLibrary.cs
    /// <summary>Builds a model built in code into a new set of its own.</summary>
    /// <param name="name">The model name (<see cref="BuiltModelNames" />).</param>
    /// <returns>The set.</returns>
    /// <exception cref="ArgumentException">There is no model of that name built in code.</exception>
    public static ModelDataSet BuildModelSet(string name)
    {
        ModelDataSet set = new ModelDataSet();
        if (name == GroundModel.Name) GroundModel.AddTo(set);
        else if (name == MorphShapeModel.Name) MorphShapeModel.AddTo(set);
        else throw new ArgumentException("There is no model named '" + name + "' built in code. Use one of ModelLibrary.BuiltModelNames.", nameof(name));
        return set;
    }
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/ModelLibrary.cs
    private static ModelBlob Write(ModelDataSet set)
    {
        byte[] bytes = ModelDataWriter.Write(set);
        List<ModelBlobEntry> entries = new List<ModelBlobEntry>(set.Models.Count);
        for (int index = 0; index < set.Models.Count; index++)
        {
            ModelData model = set.Models[index];
            long triangles = 0;
            foreach (ModelMeshData mesh in model.Meshes)
            {
                foreach (ModelPrimitiveData primitive in mesh.Primitives) triangles += primitive.IndexCount / 3;
            }

            entries.Add(new ModelBlobEntry(model.Name, index, model.Vertices.Length, (int)triangles, model.Warnings.ToArray()));
        }

        return new ModelBlob(bytes, entries, set.Textures.Count);
    }
```

The action:

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Controllers/ModelsController.cs
    /// <summary>
    /// The model data blob of a model BUILT IN CODE (a set of one model): api/models/ground.cbmd (the Viewer scene's
    /// ground) and api/models/morph-shape.cbmd (the morph-target shape of the "Morph targets" scene). Every other model
    /// is a file (<see cref="ModelFile" />).
    /// </summary>
    /// <param name="name">The model's name.</param>
    /// <returns>The blob (application/octet-stream), 304 when the caller's copy is current, or 404 for any other name.</returns>
    [HttpGet("{name}.cbmd")]
    [WireFile]
    public IActionResult ModelData(string name)
    {
        ModelBlob blob = library.GetModelBlob(name);
        if (blob == null) return new ApiProblemResult(ApiProblems.NotFound("There is no model built in code named '" + name + "'. The models built in code are " + string.Join(" and ", ModelLibrary.BuiltModelNames) + "; every other model is a file below api/models/files/."));
        Response.Headers.CacheControl = BlobCacheControl;
        return File(blob.Bytes, ModelDataFormat.ContentType, null, new EntityTagHeaderValue(blob.ETag));
    }
```

**Watch for.**
- glTF colour factors are linear. GroundModel converts its sRGB green with the
  standard sRGB-to-linear curve (its private `Linear` helper) before putting it
  in `BaseColorFactor`.
- `ModelDataWriter.Write` checks every reference, range and size first and says
  which record is wrong; its output is deterministic, which the tests rely on.
- The Graphics package, referenced from a backend library, must exclude its
  build assets (see
  [Reference an add-in package from a backend library without its crate copy](#reference-an-add-in-package-from-a-backend-library-without-its-crate-copy)).
- A glTF file needs none of this: the crate reads .gltf and .glb files itself in
  the browser. The writer is for models you make or convert in .NET.

**See also.** "Load a model the backend builds in code from its blob" for the
frontend half; CodeBrix.WebPlatform.WebGpu AGENT-README, CORE API REFERENCE:
MODEL DATA (the .NET writer), which also describes serving the blob this way.

### Build a morph-target model with a weights clip in code

**When you want this.** You want a model whose shape blends between targets - for
a demonstration, a procedural effect, or data you compute - and an animation clip
that drives the blend weights, all without an asset file.

**The shape.** Build the base mesh as `ModelVertex` records. For each target,
compute the fully morphed positions, store position deltas and normal deltas
(the morphed shape's normals minus the base's, so the light follows the shape)
as a `ModelMorphTargetData` on the primitive. Give the mesh and node default
weights, and add a `ModelAnimationData` whose one channel targets the node's
`AnimationPath.Weights`, with `ComponentCount` equal to the number of targets.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/BuiltModels/MorphShapeModel.cs
        foreach (Func<Vector3, Vector3> shape in Shapes())
        {
            Vector3[] morphed = new Vector3[count];
            Vector3[] positionDeltas = new Vector3[count];
            for (int index = 0; index < count; index++)
            {
                morphed[index] = shape(positions[index]);
                positionDeltas[index] = morphed[index] - positions[index];
            }

            Vector3[] morphedNormals = Normals(morphed, triangles);
            Vector3[] normalDeltas = new Vector3[count];
            for (int index = 0; index < count; index++) normalDeltas[index] = morphedNormals[index] - normals[index];
            primitive.MorphTargets.Add(new ModelMorphTargetData { PositionDeltas = positionDeltas, NormalDeltas = normalDeltas });
        }

        float[] rest = new float[TargetNames.Count];
        ModelData model = new ModelData
        {
            Name = Name,
            Vertices = vertices,
            Indices = triangles,
            IndexFormat = ModelIndexFormat.Uint16,
        };
        model.Meshes.Add(new ModelMeshData { Name = "shape", Primitives = { primitive }, DefaultMorphWeights = rest });
        // A warm coral, glossy enough to show the shape in its highlights.
        model.Materials.Add(new ModelMaterialData { Index = 0, Name = "coral", BaseColorFactor = new Vector4(0.80f, 0.28f, 0.20f, 1f), MetallicFactor = 0f, RoughnessFactor = 0.35f });
        model.Nodes.Add(new ModelNodeData { Name = "shape", Mesh = 0, DefaultMorphWeights = (float[])rest.Clone(), InScene = true });
        model.RootNodes.Add(0);
        model.Animations.Add(new ModelAnimationData
        {
            Name = ClipName,
            Channels = { new ModelAnimationChannelData { Node = 0, Path = AnimationPath.Weights, Interpolation = AnimationInterpolation.Linear, ComponentCount = TargetNames.Count, Times = KeyTimes(), Values = KeyValues() } },
        });
        return model;
```

The key times and values: three weights per key, each target rising to 1 and
falling back in turn:

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/BuiltModels/MorphShapeModel.cs
    /// <summary>The key times: one every second, 0 to <see cref="ClipSeconds" />.</summary>
    /// <returns>The times.</returns>
    public static float[] KeyTimes() => new[] { 0f, 1f, 2f, 3f, 4f, 5f, 6f };

    /// <summary>The key values, three weights per key: each target rises to 1 and falls back in turn.</summary>
    /// <returns>The values.</returns>
    public static float[] KeyValues() => new[]
    {
        0f, 0f, 0f,
        1f, 0f, 0f,
        0f, 0f, 0f,
        0f, 1f, 0f,
        0f, 0f, 0f,
        0f, 0f, 1f,
        0f, 0f, 0f,
    };
```

**Watch for.**
- `Values` holds `ComponentCount` numbers per key time; the test checks
  `Values.Length == Times.Length * 3`.
- Normal deltas need the morphed shape's own smooth normals; the sample computes
  them with area-weighted face normals welded at the seam and poles
  (`Normals`), so lighting stays smooth where the sphere's UV seam duplicates
  vertices.
- The model goes out through the same blob path as the ground
  (`ModelLibrary.BuiltModelNames`, `api/models/morph-shape.cbmd`).

### Serve fonts by file name so a new font needs no code

**Also seen in.** `frontends/graphics/src/text_scene.rs` (the graphics application fetches fonts through the same action and keeps them in the page cache).

**When you want this.** Your frontend draws text with the WebGpu add-ins, which
take font bytes and never use system fonts, and you want to add a font by
dropping its file (and its licence file) into a folder.

**The shape.** FontLibrary finds every `.ttf` and `.otf` resource under `Fonts/`
when it is made and knows each by its file name in lower case. One `[WireFile]`
action, `api/fonts/{file}`, answers with `font/ttf` or `font/otf`; an unknown
name is a 404 problem body that lists the fonts there are. The frontend chooses
which fonts it asks for, by name, and registers the bytes with the animation
crate's `FontRegistry`.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/FontLibrary.cs
    /// <summary>A font by its name (its file name; any case), read once and kept; null when there is no such font.</summary>
    /// <param name="name">The font's name, such as "roboto-regular.ttf".</param>
    /// <returns>The font file, or null.</returns>
    public FontFile GetFont(string name)
    {
        if (name == null) return null;
        string key = name.ToLowerInvariant();
        if (!resources.TryGetValue(key, out string resource)) return null;
        return fonts.GetOrAdd(key, found => new Lazy<FontFile>(() => new FontFile(found, Read(resource), ContentTypeOf(found)), LazyThreadSafetyMode.ExecutionAndPublication)).Value;
    }
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Controllers/FontsController.cs
    /// <summary>A font file by its name (its file name, such as "roboto-regular.ttf" or "opensans-regular.ttf").</summary>
    /// <param name="file">The font's file name.</param>
    /// <returns>The file (font/ttf or font/otf), 304 when the caller's copy is current, or 404 with the standard problem body.</returns>
    [HttpGet("{file}")]
    [WireFile]
    public IActionResult FontFile(string file)
    {
        Assets.FontFile font = library.GetFont(file);
        if (font == null) return new ApiProblemResult(ApiProblems.NotFound("There is no font named '" + file + "'. The fonts are: " + string.Join(", ", library.FontNames) + "."));
        Response.Headers.CacheControl = ModelsController.BlobCacheControl;
        return File(font.Bytes, font.ContentType, null, new EntityTagHeaderValue(font.ETag));
    }
```

The frontend half, in the animation application:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
/// The fonts the demo draws with, by the backend's name for them (the font file's name in lower
/// case), with a name for messages: Roboto FIRST, so it is the registry's default (the font
/// the scenes are laid out for), then Open Sans (the missing-characters scene and the SVG text).
const FONT_FILES: [(&str, &str); 2] = [("roboto-regular.ttf", "Roboto"), ("opensans-regular.ttf", "Open Sans")];

/// Fetches the demo's fonts from the backend once (the generated `font_file_bytes` call),
/// registers them in FONT_FILES' order - and its decoded picture, then shows the demo.
async fn load_fonts() -> Result<FontRegistry, String> {
    let registry = FontRegistry::new();
    for (file, family) in FONT_FILES {
        let bytes = fonts::font_file_bytes(file).await.map_err(|e| format!("The font {family} ({file}) could not be read from the backend: {}", e.message()))?;
        set_svg_font(bytes.clone());
        registry.register_font(bytes, None)?;
    }
```

**Watch for.**
- A new font is its file and its licence file in a new `Fonts/<pack>/` folder, an
  entry in the sample's THIRD-PARTY-NOTICES.txt, and the frontend asking for it
  by name; nothing in the backend changes.
- The first registered font is the registry's default: the sample lists Roboto
  first for that reason.
- The sample's fonts are under the SIL Open Font License, each beside its
  original OFL.txt; the MAINTAINER-README allows such fonts in samples and tests
  only, never in a package.
- `font/ttf` and `font/otf` are in the default `CompressedFileTypes`, so with
  the sample's `CompressResponses = FileAnswers` the font answers are
  compressed as they are sent.

### Decode a picture on the backend and send it in the picture-pixels form

**When you want this.** The animation crate reads only PNG and JPEG files in the
browser. For any other format - or to spare the browser the decoding - decode on
the backend and send raw pixels the crate takes with no decoder at all.

**The shape.** `PictureDecoder` loads the file with CodeBrix.Imaging into
`Image<Rgba32>` and copies the root frame's pixels out (straight-alpha RGBA8,
rows top to bottom). `PicturePixels` hands them to the Animation package's
`PicturePixelsWriter.Write(rgba, width, height)`, which prepends the header
("CBPX", major and minor version, width, height), and computes an ETag. A
`[WireFile]` action sends the bytes as `application/octet-stream`; the frontend
calls the generated `<name>_bytes` and hands them to
`ImageSource::from_picture_pixels`.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/Internal/PictureDecoder.cs
    public static byte[] Decode(ReadOnlyMemory<byte> encoded, string what, out int width, out int height)
    {
        try
        {
            using Image<Rgba32> image = Image.Load<Rgba32>(Decoding, encoded.Span);
            ImageFrame<Rgba32> frame = image.Frames.RootFrame;
            width = frame.Width;
            height = frame.Height;
            byte[] pixels = new byte[checked(width * height * 4)];
            frame.CopyPixelDataTo(pixels);
            return pixels;
        }
        catch (Exception exception) when (exception is not OutOfMemoryException)
        {
            throw new InvalidDataException("The picture " + what + " could not be decoded: " + exception.Message, exception);
        }
    }
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/PicturePixels.cs
    public PicturePixels(string name, byte[] rgba, int width, int height)
    {
        ArgumentNullException.ThrowIfNull(name);
        ArgumentNullException.ThrowIfNull(rgba);
        if (width < 1 || height < 1 || rgba.Length != checked(width * height * 4))
        {
            throw new ArgumentException("The pixels must be width x height x 4 bytes of RGBA for a picture of at least 1 x 1.", nameof(rgba));
        }
        Name = name;
        Width = width;
        Height = height;
        byte[] bytes = PicturePixelsWriter.Write(rgba, width, height);
        Bytes = bytes;
        ETag = "\"" + Convert.ToHexStringLower(SHA256.HashData(bytes)) + "\"";
    }
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Controllers/PicturesController.cs
    /// <summary>The Kenney "Cube Pets" colour map (CC0), 512 x 512, as decoded pixels.</summary>
    /// <returns>The pixels (application/octet-stream), or 304 when the caller's copy is current.</returns>
    [HttpGet("cube-pets-colormap.rgba")]
    [WireFile]
    public IActionResult CubePetsColormap() => Send(library.CubePetsColormap);
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Controllers/PicturesController.cs
    private IActionResult Send(PicturePixels picture)
    {
        Response.Headers.CacheControl = ModelsController.BlobCacheControl;
        return File(picture.Bytes, PictureLibrary.PixelContentType, null, new EntityTagHeaderValue(picture.ETag));
    }
```

The frontend half:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
    // The picture the backend decoded (pixels: width, height, RGBA) - for the "images" scene.
    let pixels = pictures::cube_pets_colormap_bytes().await.map_err(|e| format!("The picture could not be read from the backend: {}", e.message()))?;
    set_backend_picture(from_pixel_form(&pixels)?);
```

**Watch for.**
- The decoding `Configuration` is a clone of the default with
  `PreferContiguousImageBuffers = true`, so `CopyPixelDataTo` copies one block.
- Every exception but out-of-memory is rethrown as `InvalidDataException` naming
  what could not be decoded.
- The Animation package's .NET side has no imaging dependency: it writes pixels
  the backend decoded. The imaging library is the assets project's own
  reference, used for this picture only.
- A picture can just as well be made in code: `PictureLibrary.LottieBadge` fills
  an RGBA buffer itself and goes out through the same `PicturePixels` wrapper
  (`api/pictures/lottie-badge.rgba`).
- `PicturePixels` refuses a buffer whose length is not width x height x 4.
- The pixels are uncompressed; `application/octet-stream` is in the default
  `CompressedFileTypes`, so `CompressResponses = FileAnswers` compresses them on
  the way out.

### Serve a picture as a PNG or JPEG file for the browser to decode

**When you want this.** The picture is already a PNG or JPEG (or you can make one
on the backend), and you would rather send the small compressed file and let the
animation crate decode it with `ImageSource::from_png` or
`ImageSource::from_jpeg`.

**The shape.** A small wrapper per format checks the file's signature in its
constructor and computes an ETag; a `[WireFile]` action answers with
`image/png` or `image/jpeg`. The JPEG here is made on the backend from the PNG
with CodeBrix.Imaging's JPEG encoder at a fixed quality.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/PngFile.cs
    public PngFile(byte[] bytes)
    {
        ArgumentNullException.ThrowIfNull(bytes);
        if (bytes.Length < 8 || bytes[0] != 0x89 || bytes[1] != (byte)'P' || bytes[2] != (byte)'N' || bytes[3] != (byte)'G')
        {
            throw new ArgumentException("The bytes are not a PNG file (they do not start with the PNG signature).", nameof(bytes));
        }
        Bytes = bytes;
        ETag = "\"" + Convert.ToHexStringLower(SHA256.HashData(bytes)) + "\"";
    }
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/Internal/PictureDecoder.cs
    public static byte[] ToJpeg(ReadOnlyMemory<byte> encoded, string what, int quality)
    {
        try
        {
            using Image<Rgba32> image = Image.Load<Rgba32>(Decoding, encoded.Span);
            using MemoryStream stream = new MemoryStream();
            image.SaveAsJpeg(stream, new JpegEncoder { Quality = quality });
            return stream.ToArray();
        }
        catch (Exception exception) when (exception is not OutOfMemoryException)
        {
            throw new InvalidDataException("The picture " + what + " could not be converted to JPEG: " + exception.Message, exception);
        }
    }
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Controllers/PicturesController.cs
    /// <summary>The same colour map as the PNG FILE itself (CC0), which the frontend's crate decodes (ImageSource::from_png).</summary>
    /// <returns>The PNG file (image/png), or 304 when the caller's copy is current.</returns>
    [HttpGet("cube-pets-colormap.png")]
    [WireFile]
    public IActionResult CubePetsColormapPng()
    {
        Response.Headers.CacheControl = ModelsController.BlobCacheControl;
        PngFile png = library.CubePetsColormapPng;
        return File(png.Bytes, PictureLibrary.PngContentType, null, new EntityTagHeaderValue(png.ETag));
    }

    /// <summary>The same colour map as a JPEG FILE made from it on the backend (CC0), which the frontend's crate decodes (ImageSource::from_jpeg).</summary>
    /// <returns>The JPEG file (image/jpeg), or 304 when the caller's copy is current.</returns>
    [HttpGet("cube-pets-colormap.jpg")]
    [WireFile]
    public IActionResult CubePetsColormapJpeg()
    {
        Response.Headers.CacheControl = ModelsController.BlobCacheControl;
        JpegFile jpeg = library.CubePetsColormapJpeg;
        return File(jpeg.Bytes, PictureLibrary.JpegContentType, null, new EntityTagHeaderValue(jpeg.ETag));
    }
```

The frontend half:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
    // The same picture as the PNG FILE itself, decoded here by the crate (ImageSource::from_png).
    let png = pictures::cube_pets_colormap_png_bytes().await.map_err(|e| format!("The PNG file could not be read from the backend: {}", e.message()))?;
    set_backend_png_picture(codebrix_webgpu_animation::images::ImageSource::from_png(&png)?);
    // The same picture as a JPEG FILE the backend made from it, decoded here by the crate (ImageSource::from_jpeg).
    let jpeg = pictures::cube_pets_colormap_jpeg_bytes().await.map_err(|e| format!("The JPEG file could not be read from the backend: {}", e.message()))?;
    set_backend_jpeg_picture(codebrix_webgpu_animation::images::ImageSource::from_jpeg(&jpeg)?);
```

**Watch for.**
- JPEG has no alpha: the encoder drops it.
- The crate does not apply a JPEG's EXIF orientation, ICC profiles or PNG gamma
  chunks (WebGpu AGENT-README, PICTURES AND SPRITES); rotate a photo before
  saving it.
- PNG and JPEG are not in the default `CompressedFileTypes`: they are compressed
  already and go out as they are.

### Serve a fixed set of text documents through one action each

**Also seen in.** `backend/GraphicsDemo.Api/Controllers/LottieController.cs` with `LottieLibrary.cs` (five Lottie JSON files), `CaptionsController.cs` with `CaptionLibrary.cs` (one SRT file); `frontends/animation/src/demo/svg_files.rs`.

**When you want this.** The frontend needs a known handful of text resources -
SVG documents, Lottie animations, a caption file - and you want each to have its
own named function in the generated client rather than a name the frontend has
to spell.

**The shape.** The library defines a constant per document and refuses any other
name with an `ArgumentException` that says what to use. The controller has one
`[WireFile]` action per document, each with a fixed route ending in the file's
extension, all going through one private helper that sets the caching and the
ETag. The generated client gets `gear_train_svg_bytes()`,
`many_shapes_json_bytes()`, `caption_scene_srt_bytes()` and so on.

**Code.**

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/SvgDocumentLibrary.cs
    /// <summary>The content type an SVG document is served with.</summary>
    public const string SvgContentType = "image/svg+xml";

    /// <summary>Every document name, in the order the scenes use them.</summary>
    public static readonly IReadOnlyList<string> Names = new[] { GearTrain, Clock, SmilScene, CssScene, Features };
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Controllers/SvgDocumentsController.cs
    /// <summary>The gear train of the "svg-parts" scene.</summary>
    /// <returns>The file, or 304 when the caller's copy is current.</returns>
    [HttpGet("gear-train.svg")]
    [WireFile]
    public IActionResult GearTrainSvg() => Document(SvgDocumentLibrary.GearTrain);
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Api/Controllers/SvgDocumentsController.cs
    private IActionResult Document(string name)
    {
        Response.Headers.CacheControl = ModelsController.BlobCacheControl;
        return File(library.Get(name), SvgDocumentLibrary.SvgContentType, null, new EntityTagHeaderValue(library.GetETag(name)));
    }
```

A text file's content type carries its charset:

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/CaptionLibrary.cs
    /// <summary>The content type a SubRip file is served with (UTF-8 text).</summary>
    public const string SubRipContentType = "text/plain; charset=utf-8";
```

```csharp
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/backend/GraphicsDemo.Assets/LottieLibrary.cs
    /// <summary>The content type a Lottie file is served with (JSON, UTF-8).</summary>
    public const string LottieContentType = "application/json; charset=utf-8";
```

The frontend reads them all once, before it shows anything:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
    // The captions scene's cues (SRT text) - a text resource of the backend, like the fonts.
    let srt = captions::caption_scene_srt_bytes().await.map_err(|e| format!("The caption file could not be read from the backend: {}", e.message()))?;
    set_backend_captions(String::from_utf8(srt).map_err(|_| "The caption file from the backend is not UTF-8 text.".to_string())?);
    // The SVG scenes' documents (SVG text) - resources of the backend too.
    fetch_svg_documents().await?;
    // The Lottie scenes' animations (Lottie JSON) - resources of the backend too, read once here.
    let read = |e: codebrix_webplatform::api::ApiError| format!("A Lottie file could not be read from the backend: {}", e.message());
    set_backend_lottie("A_many_shapes.json", &lottie::many_shapes_json_bytes().await.map_err(read)?)?;
    set_backend_lottie("B_painterly.json", &lottie::painterly_json_bytes().await.map_err(read)?)?;
    set_backend_lottie("C_busy_scene.json", &lottie::busy_scene_json_bytes().await.map_err(read)?)?;
    set_backend_lottie("D_features.json", &lottie::features_json_bytes().await.map_err(read)?)?;
    set_backend_lottie("E_image_layer.json", &lottie::image_layer_json_bytes().await.map_err(read)?)?;
```

**Watch for.**
- One action per file trades a little controller code for a frontend that cannot
  ask for a name that does not exist. For a set that grows, compare the fonts
  (one action, a name parameter) or a file source (the platform's AGENT-README,
  FILE SOURCES).
- The route is the file name the browser sees ("many-shapes.json"); the
  embedded resource can keep another name ("A_many_shapes.json").
- `text/*` and `image/svg+xml` (through `*/*+xml`) are in the default
  `CompressedFileTypes`, and a `[WireFile]` answer of a JSON type is
  compressed whatever that set holds, so `CompressResponses = FileAnswers`
  compresses all three kinds.

## Fetching in the graphics frontend

### Fetch a glTF model and every file it names through the generated client

**Also seen in.** `frontends/animation/src/demo/live_pickup.rs` (the animation application fetches five of the same model files for one scene); `frontends/graphics/src/demos/kit.rs`.

**When you want this.** The frontend has to turn the backend's model files into
GPU models. The graphics crate does no networking, and a browser cannot wait for
a fetch inside a call, so the application fetches everything first and hands the
loader a lookup function.

**The shape.** Step one, `fetch`: for each requested model, fetch its file
through the generated client, parse it (`GltfDocument::parse`), ask it which
files it names with the pack folder as the base address
(`GltfDocument::external_files`), and fetch each address once. An address
`<pack>/<file>` or `<pack>/<folder>/<file>` maps onto the backend's two actions.
Step two, `add_models`: build each model into one `GltfModelSet`, the lookup
answering from what step one brought; `create_models` then makes the GPU models,
and an image named by several models of the set is decoded and uploaded once.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/model_files.rs
//! The MODEL FILES a scene draws: .glb files the backend serves UNCHANGED (api/models/files/...),
//! read here by the graphics crate's glTF loader. Nothing is converted on the backend.
//!
//! Loading is the loader's two steps, with the application doing the fetching (the crate does no
//! networking, and a browser cannot wait for a fetch inside a call):
//!
//! 1. [`fetch`]: for each model, fetch its file through the generated client, parse it
//!    ([`GltfDocument::parse`]) and ask it which files it names
//!    ([`GltfDocument::external_files`], with the model's PACK FOLDER as the base address - so the
//!    pack's shared `Textures/colormap.png` is ONE address, `<pack>/Textures/colormap.png`, for
//!    every model of the pack), and fetch each of those once. Every file's bytes are kept for the
//!    life of the page (page_cache.rs).
//! 2. In the layer, [`add_models`] builds each model into the scene's ONE [`GltfModelSet`], the
//!    file function answering from what step 1 fetched; then `GltfModelSet::create_models` makes
//!    the GPU models. An image named by several models of the set is decoded and uploaded once.
//!
//! The addresses map onto the backend's two [WireFile] actions: `<pack>/<file>` is
//! `models::model_file_bytes(pack, file)` and `<pack>/<folder>/<file>` is
//! `models::model_folder_file_bytes(pack, folder, file)`.
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/model_files.rs
/// Fetches an address below the backend's models folder through the generated client: its
/// `<pack>/<file>` and `<pack>/<folder>/<file>` actions. The bytes are kept for the life of the
/// page under the address (a second scene asks for nothing).
async fn fetch_address(address: &str) -> Result<Rc<Vec<u8>>, String> {
    let parts: Vec<&str> = address.split('/').collect();
    let key = format!("model-file:{address}");
    let message = |e: codebrix_webplatform::api::ApiError| format!("The model file '{address}' could not be read from the backend: {}", e.message());
    match parts.as_slice() {
        [pack, file] => page_cache::bytes(&key, async { models::model_file_bytes(pack, file).await.map_err(message) }).await,
        [pack, folder, file] => page_cache::bytes(&key, async { models::model_folder_file_bytes(pack, folder, file).await.map_err(message) }).await,
        _ => Err(format!("The model file '{address}' is not one the backend serves: a model's files are <pack>/<file> or <pack>/<folder>/<file>.")),
    }
}

/// Fetches and parses the model files, then fetches every file they name (each address once).
pub async fn fetch(requests: &[ModelFileRequest]) -> Result<ModelFiles, String> {
    let started = now_ms();
    let mut models = Vec::with_capacity(requests.len());
    let mut files: HashMap<String, Rc<Vec<u8>>> = HashMap::new();
    let mut bytes = 0usize;
    let mut file_count = 0usize;
    for request in requests {
        let model = fetch_address(&request.file).await?;
        bytes += model.len();
        file_count += 1;
        let document = GltfDocument::parse(&model).map_err(|e| format!("The model file '{}' could not be read: {e}", request.file))?;
        for external in document.external_files(Some(&request.pack), true) {
            if files.contains_key(&external.address) {
                continue;
            }
            let file = fetch_address(&external.address).await?;
            bytes += file.len();
            file_count += 1;
            files.insert(external.address, file);
        }
        models.push(ModelFileEntry { name: request.name.clone(), pack: request.pack.clone(), document });
    }
    Ok(ModelFiles { models: Rc::new(models), files: Rc::new(files), bytes, file_count, fetch_ms: ((now_ms() - started) * 10.0).round() / 10.0 })
}

/// Builds the models `which` names (indices into `files.models`) into `set`, in that order, each
/// with its pack folder as the base address, the file function answering from what [`fetch`]
/// brought, with `options`. Returns each model's index in the set.
pub fn add_models(set: &mut GltfModelSet, files: &ModelFiles, which: &[usize], options: &GltfLoadOptions) -> Result<Vec<usize>, String> {
    let lookup = |address: &str| files.files.get(address).map(|bytes| bytes.as_slice());
    let mut added = Vec::with_capacity(which.len());
    for &index in which {
        let Some(entry) = files.models.get(index) else {
            return Err(format!("There is no model {index} among the {} fetched.", files.models.len()));
        };
        let at = set.add(&entry.document, &entry.name, Some(&entry.pack), &lookup, options).map_err(|e| format!("The model '{}' could not be built: {e}", entry.name))?;
        added.push(at);
    }
    Ok(added)
}
```

The scene that uses it asks the backend's scene description which model is a
file and which is a blob:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_scene.rs
/// Fetches the description, then the model files (and what they name) and the blobs of the models
/// built in code - or takes them from what the page kept.
async fn load() -> Result<Loaded, String> {
    let scene = page_cache::viewer_scene(async { models::scene().await.map_err(|e| format!("The scene's description could not be read from the backend: {}", e.message())) }).await?;
    let models = load_scene_models(&scene).await?;
    Ok(Loaded { scene, models })
}

/// The scene's models: the model files through the glTF loader's fetch step, the models built in
/// code (no file: the ground) as blobs. Shared with the "On the page" scene.
pub async fn load_scene_models(scene: &ViewerSceneData) -> Result<ViewerModels, String> {
    let requests: Vec<ModelFileRequest> = scene.models.iter().filter(|m| !m.file.is_empty()).map(|m| ModelFileRequest { name: m.name.clone(), file: m.file.clone(), pack: m.pack.clone() }).collect();
    let files: ModelFiles = model_files::fetch(&requests).await?;
    let mut blobs = Vec::new();
    for model in scene.models.iter().filter(|m| m.file.is_empty()) {
        let name = model.name.clone();
        let bytes = page_cache::bytes(&format!("model:{name}"), async { models::model_data_bytes(&name).await.map_err(|e| format!("The model '{name}' could not be read from the backend: {}", e.message())) }).await?;
        blobs.push((model.index as usize, bytes));
    }
    Ok(ViewerModels { files, blobs: Rc::new(blobs) })
}
```

**Watch for.**
- Using the pack folder as the base address makes a pack's shared
  `Textures/colormap.png` ONE address for every model of the pack, so it is
  fetched once and uploaded once.
- Pass the SAME base address to `external_files` and to `set.add`: the build
  asks its file function for exactly the addresses `external_files` returned.
- The struct holding the fetched files implements `PartialEq` by `Rc`
  identity so it can be a Dioxus component property cheaply.
- Every failure becomes a sentence that names the file, for the page's failure
  message.
- The generated functions are written by the build into `src/generated`
  (read-only, rewritten every build); `models::model_file_bytes` is one of the
  three functions every `[WireFile]` action gets (`_url`, `_bytes`, `_stream`).

**See also.** "Serve model files unchanged from [WireFile] actions without
forming a file path" for the backend half; "Load a model the backend builds in
code from its blob"; "Fetch glTF model files and the files they name from the
backend before the page starts" for the same loader in the animation frontend;
AGENT-README.txt, LOADING glTF MODELS (`GltfDocument`, `GltfModelSet` and
SHARING).

### Load a model the backend builds in code from its blob

**Also seen in.** model_scene.rs (the morph-target shape)

**When you want this.** Some geometry is generated on the server (a ground,
a procedural shape) rather than authored as a glTF file.

**The shape.** The backend serves the model as a model-data blob through a
generated `_bytes` call; the frontend fetches it through the page cache and
`graphics.load_model(&bytes, &ModelLoadOptions::default())` makes the GPU
model.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_scene.rs
    for model in scene.models.iter().filter(|m| m.file.is_empty()) {
        let name = model.name.clone();
        let bytes = page_cache::bytes(&format!("model:{name}"), async { models::model_data_bytes(&name).await.map_err(|e| format!("The model '{name}' could not be read from the backend: {}", e.message())) }).await?;
        blobs.push((model.index as usize, bytes));
    }
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer.rs
        for (index, bytes) in self.loaded.blobs.iter() {
            let model = self.graphics.load_model(bytes, &ModelLoadOptions::default()).map_err(|e| e.to_string())?;
            if let Some(slot) = models.get_mut(*index) {
                *slot = Some(model);
            }
        }
```

**See also.** "Build a model in code on the backend and serve it as a model
data blob" for the backend half; "Keep what the page fetched for the life of
the page" for the page cache the blob goes through.

### Keep what the page fetched for the life of the page

**Also seen in.** `frontends/graphics/src/text_scene.rs` (fonts kept under "font:<file>"), `frontends/graphics/src/demos/kit.rs` and `model_scene.rs` ("model:<name>"), `model_files.rs`, `more_scene.rs` and the other scenes of `demos/` (every fetch of the graphics frontend goes through it).

**When you want this.** The page shows several scenes behind buttons, and coming
back to a scene should not ask the backend again for models, blobs, a panorama
or the scene description it already has.

**The shape.** A thread-local map from a key ("model-file:survival-kit/tree.glb",
"model:ground", "environment:small-cathedral") to `Rc<Vec<u8>>`, and one slot
for the typed scene description. `bytes(key, fetch)` returns what is kept or
awaits the fetch future and keeps a success; a failure is not kept, so the next
visit asks again. A component can also read what is kept without asking
(`kept_bytes`) to start in the loaded state.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/page_cache.rs
//! What the page keeps of what it fetched from the backend, for the life of the page: the bytes
//! of each model file, model-data blob and panorama, and the Viewer's scene description. A scene that is
//! selected again takes them from here and asks the backend for nothing; a failed request is not
//! kept, so the next visit asks again.
//!
//! This is the application's own memory (a page that never switches scenes would need none).
//! Across a page RELOAD the browser's HTTP cache takes over: the platform's client reads a file
//! answer as bytes with the fetch cache mode "no-cache", so the browser KEEPS the answer and
//! REVALIDATES it with the backend on the next request (sending the ETag back); the backend
//! answers 304 with no body while the file is unchanged, and the browser hands over the bytes it
//! kept (see the sample's MAINTAINER-README).

use std::cell::RefCell;
use std::collections::HashMap;
use std::future::Future;
use std::rc::Rc;

use crate::generated::models::ViewerScene as ViewerSceneData;

thread_local! {
    /// The bytes fetched so far, by the name of what they are ("model-file:survival-kit/tree.glb",
    /// "model:ground", ...).
    static BYTES: RefCell<HashMap<String, Rc<Vec<u8>>>> = RefCell::new(HashMap::new());
    /// The Viewer's scene description, once fetched.
    static VIEWER_SCENE: RefCell<Option<ViewerSceneData>> = const { RefCell::new(None) };
}

/// The bytes kept under `key`, or those `fetch` brings (kept under `key` when it succeeds).
pub async fn bytes<F>(key: &str, fetch: F) -> Result<Rc<Vec<u8>>, String>
where
    F: Future<Output = Result<Vec<u8>, String>>,
{
    if let Some(kept) = BYTES.with(|bytes| bytes.borrow().get(key).cloned()) {
        return Ok(kept);
    }
    let fetched = Rc::new(fetch.await?);
    BYTES.with(|bytes| bytes.borrow_mut().insert(key.to_string(), fetched.clone()));
    Ok(fetched)
}

/// The Viewer's scene description kept, or the one `fetch` brings (kept when it succeeds).
pub async fn viewer_scene<F>(fetch: F) -> Result<ViewerSceneData, String>
where
    F: Future<Output = Result<ViewerSceneData, String>>,
{
    if let Some(kept) = VIEWER_SCENE.with(|scene| scene.borrow().clone()) {
        return Ok(kept);
    }
    let fetched = fetch.await?;
    VIEWER_SCENE.with(|scene| *scene.borrow_mut() = Some(fetched.clone()));
    Ok(fetched)
}

/// The bytes kept under `key`, if they were fetched before (without asking for them).
pub fn kept_bytes(key: &str) -> Option<Rc<Vec<u8>>> {
    BYTES.with(|bytes| bytes.borrow().get(key).cloned())
}
```

A caller hands the generated client's call as the future, mapping its error
to a string:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/text_scene.rs
        let bytes = page_cache::bytes(&format!("font:{file}"), async move { fonts::font_file_bytes(file).await.map_err(|e| e.message().to_string()) })
```

A large file fetched only when the user first asks for it, through the same
cache:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_scene.rs
    let switch_environment = move |_| {
        let next = if environment() == EnvironmentChoice::ProceduralSky { EnvironmentChoice::Cathedral } else { EnvironmentChoice::ProceduralSky };
        if next == EnvironmentChoice::Cathedral && *panorama.peek() == PanoramaBytes::NotRequested {
            // Fetched once, the first time; the layer builds the environment when the bytes are here.
            panorama.set(PanoramaBytes::Loading);
            spawn(async move {
                let result = page_cache::bytes(PANORAMA_KEY, async { environments::small_cathedral_bytes().await.map_err(|error| format!("The panorama could not be read from the backend: {}", error.message())) }).await;
                panorama.set(match result {
                    Ok(bytes) => PanoramaBytes::Loaded(bytes),
                    Err(message) => PanoramaBytes::Failed(message),
                });
            });
        }
```

**Watch for.**
- This is the application's own memory, for one page load. Across a reload the
  browser's HTTP cache and the backend's ETags take over.
- The fetch is a future passed in, not a closure: the caller builds the
  generated call, and the cache never knows which action it is.
- WebAssembly in the page is single-threaded, so `thread_local!` with `RefCell`
  is the whole synchronisation story.
- Two visits that start before the first fetch finishes both fetch: the cache
  keeps results, not requests in flight.

**See also.** "Give every served file a strong ETag and let caches revalidate
it" in BLUEPRINTS-ApplicationAndBuild.md; "Show a loading line, then a failure
message or the GPU scene, from one resource".

### Show a loading line, then a failure message or the GPU scene, from one resource

**Also seen in.** model_scene.rs, page_scene.rs, demos/mod.rs

**When you want this.** A 3D scene needs files from the backend before the
canvas can start; the visitor should see that it is loading, and a clear
message - with what to do - if a request fails.

**The shape.** `use_resource(load)` runs the async loader; the component
matches on its state: `None` is the loading line (`role="status"`),
`Some(Err)` the message (`role="alert"`), `Some(Ok)` the canvas component,
handed the loaded data as properties. The canvas therefore mounts only with
everything it needs.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_scene.rs
/// Fetches the description, then the model files (and what they name) and the blobs of the models
/// built in code - or takes them from what the page kept.
async fn load() -> Result<Loaded, String> {
    let scene = page_cache::viewer_scene(async { models::scene().await.map_err(|e| format!("The scene's description could not be read from the backend: {}", e.message())) }).await?;
    let models = load_scene_models(&scene).await?;
    Ok(Loaded { scene, models })
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/graphics/src/viewer_scene.rs
/// The loading line, the failure message, or the canvas.
#[component]
pub fn ViewerScene(context: GpuContext) -> Element {
    let loaded = use_resource(load);
    let state = loaded.read();
    match &*state {
        None => rsx! { p { id: "viewer-loading", role: "status", class: "rounded-lg bg-slate-900 p-4 text-sm text-slate-300 ring-1 ring-white/10", "Loading the viewer's models from the backend..." } },
        Some(Err(message)) => rsx! {
            div { id: "viewer-failed", role: "alert", class: "rounded-lg border border-red-400/40 bg-red-400/10 p-5 text-red-100",
                p { class: "text-lg font-semibold text-red-200", "The viewer's models could not be loaded" }
                p { class: "mt-2 text-sm", "{message}" }
                p { class: "mt-2 text-sm", "Check that the backend is running, then switch to another scene and back to try again." }
            }
        },
        Some(Ok(loaded)) => rsx! { ViewerCanvas { context: context.clone(), scene: loaded.scene.clone(), models: loaded.models.clone() } },
    }
}
```

**Watch for.** Every error message carries the generated client's
`e.message()` plus what was being fetched, so the alert says which file
failed. Because the page cache keeps nothing that failed, switching scenes and
back retries.

## Fetching in the animation frontend

### Fetch every resource from the backend once before the first scene

**Also seen in.** CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/live_pickup.rs (fetch_scene_models), svg_files.rs (fetch_svg_documents)

**When you want this.** Scenes that draw from fonts, pictures, caption text,
SVG documents and Lottie files, where every one of those comes from the
backend. The scenes should never wait or fetch while they draw: everything is
there before the catalogue is built.

**The shape.** One `async fn` calls the generated `_bytes` functions (one per
backend file action) in order, turns each `ApiError` into a message with
`e.message()`, decodes or parses what needs it, and hands each result to the
module that keeps it (`set_backend_picture`, `set_backend_captions`,
`set_backend_lottie` ...). A component runs it with `use_resource`; while it is
pending it shows a line of text, on failure the message, and on success the
demo page with the font registry the function returns.

**Code.**

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
    // The picture the backend decoded (pixels: width, height, RGBA) - for the "images" scene.
    let pixels = pictures::cube_pets_colormap_bytes().await.map_err(|e| format!("The picture could not be read from the backend: {}", e.message()))?;
    set_backend_picture(from_pixel_form(&pixels)?);
    // The same picture as the PNG FILE itself, decoded here by the crate (ImageSource::from_png).
    let png = pictures::cube_pets_colormap_png_bytes().await.map_err(|e| format!("The PNG file could not be read from the backend: {}", e.message()))?;
    set_backend_png_picture(codebrix_webgpu_animation::images::ImageSource::from_png(&png)?);
    // The same picture as a JPEG FILE the backend made from it, decoded here by the crate (ImageSource::from_jpeg).
    let jpeg = pictures::cube_pets_colormap_jpeg_bytes().await.map_err(|e| format!("The JPEG file could not be read from the backend: {}", e.message()))?;
    set_backend_jpeg_picture(codebrix_webgpu_animation::images::ImageSource::from_jpeg(&jpeg)?);
    // The captions scene's cues (SRT text) - a text resource of the backend, like the fonts.
    let srt = captions::caption_scene_srt_bytes().await.map_err(|e| format!("The caption file could not be read from the backend: {}", e.message()))?;
    set_backend_captions(String::from_utf8(srt).map_err(|_| "The caption file from the backend is not UTF-8 text.".to_string())?);
    // The SVG scenes' documents (SVG text) - resources of the backend too.
    fetch_svg_documents().await?;
    // The Lottie scenes' animations (Lottie JSON) - resources of the backend too, read once here.
    let read = |e: codebrix_webplatform::api::ApiError| format!("A Lottie file could not be read from the backend: {}", e.message());
    set_backend_lottie("A_many_shapes.json", &lottie::many_shapes_json_bytes().await.map_err(read)?)?;
    set_backend_lottie("B_painterly.json", &lottie::painterly_json_bytes().await.map_err(read)?)?;
    set_backend_lottie("C_busy_scene.json", &lottie::busy_scene_json_bytes().await.map_err(read)?)?;
    set_backend_lottie("D_features.json", &lottie::features_json_bytes().await.map_err(read)?)?;
    set_backend_lottie("E_image_layer.json", &lottie::image_layer_json_bytes().await.map_err(read)?)?;
    // The picture of that file's image layer: a badge the backend made in code (pixels).
    let badge = pictures::lottie_badge_bytes().await.map_err(|e| format!("The Lottie badge could not be read from the backend: {}", e.message()))?;
    set_backend_badge(from_pixel_form(&badge)?);
    // The "live-pickup" scene's 3D source: model files the graphics crate's glTF loader reads, and
    // the ground's blob (...).
    demo::live_pickup::fetch_scene_models().await?;
    Ok(registry)
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
/// Shows the demo once its fonts are registered.
#[component]
fn FontsPage(context: GpuContext) -> Element {
    let loaded = use_resource(load_fonts);
    let state = loaded.read();
    match &*state {
        None => rsx! { p { id: "fonts-pending", class: "text-sm text-slate-400", "Fetching the fonts from the backend..." } },
        Some(Err(reason)) => rsx! { p { id: "fonts-failed", class: "rounded-lg border border-red-400/40 bg-red-400/10 p-5 text-red-100", "{reason}" } },
        Some(Ok(registry)) => rsx! { DemoPage { context: context.clone(), fonts: registry.clone() } },
    }
}
```

**Watch for.**
- The crate never fetches anything: fonts, pictures, SVG and Lottie are always
  bytes the application hands it. Where those bytes come from is the
  application's choice; this sample's rule is "from the backend".
- `?` works across the error types because each fetch maps its error to a
  `String` first and the crate's own errors convert into the same `String`.
- A JPEG decoded with `ImageSource::from_jpeg` does not have its EXIF
  orientation applied.
- The function runs once per page load; every resource is requested once.

**See also.** "Register fonts from backend bytes in one FontRegistry" in
BLUEPRINTS-Animation-SessionsLayersAndTime.md, and the pictures, captions, SVG
and Lottie recipes in the Animation blueprint files for what each setter
keeps; "Fetch SVG documents from the backend once and keep them for every
scene"; "Read Lottie files served by the backend once and keep them by name".

### Fetch glTF model files and the files they name from the backend before the page starts

**Also seen in.** `frontends/graphics/src/model_files.rs` (the graphics frontend's loader)

**When you want this.** A frontend that draws 3D models needs their bytes
before it can build them, and a browser cannot wait inside a drawing call.
Fetching once, during the page's loading step, keeps the drawing code
synchronous.

**The shape.** The generated client calls `models::model_file_bytes(pack,
file)` and `models::model_folder_file_bytes(pack, folder, file)` serve a model
file by its address below the models folder; `GltfDocument::parse` checks it
and `external_files(Some(pack), true)` lists the buffers and images it names,
each fetched once into a map keyed by address. A model built in code on the
backend arrives as a blob through `model_data_bytes`. Everything is parked in
the scene's shared state; the page's loading function awaits
`fetch_scene_models()` with the fonts and pictures.

**Code.**

```rust
// Adapted from CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/live_pickup.rs
/// The bytes of the 3D scene's models, fetched once by the page's loading step.
#[derive(Clone)]
pub struct SceneModelBytes {
    models: Vec<(String, String, GltfDocument)>,
    files: Rc<HashMap<String, Vec<u8>>>,
    ground: Rc<Vec<u8>>,
}

/// The models of the 3D source: (name, file below the models folder, pack).
const SCENE_MODELS: [(&str, &str, &str); 5] = [
    ("archer", "kenney-mini-forest/character-archer.glb", "kenney-mini-forest"),
    ("tree", "survival-kit/tree.glb", "survival-kit"),
    ("tree-autumn", "survival-kit/tree-autumn.glb", "survival-kit"),
    ("rock-a", "survival-kit/rock-a.glb", "survival-kit"),
    ("barrel", "survival-kit/barrel.glb", "survival-kit"),
];

async fn fetch_address(address: &str) -> Result<Vec<u8>, String> {
    let parts: Vec<&str> = address.split('/').collect();
    let message = |e: codebrix_webplatform::api::ApiError| format!("The model file '{address}' could not be read from the backend: {}", e.message());
    match parts.as_slice() {
        [pack, file] => models::model_file_bytes(pack, file).await.map_err(message),
        [pack, folder, file] => models::model_folder_file_bytes(pack, folder, file).await.map_err(message),
        _ => Err(format!("The model file '{address}' is not one the backend serves.")),
    }
}

/// Fetches the 3D source's model files (and the files they name, each once) and the ground's
/// blob, for the page's loading step (...).
pub async fn fetch_scene_models() -> Result<(), String> {
    let mut list = Vec::new();
    let mut files = HashMap::new();
    for (name, file, pack) in SCENE_MODELS {
        let bytes = fetch_address(file).await?;
        let document = GltfDocument::parse(&bytes).map_err(|e| format!("The model file '{file}' could not be read: {e}"))?;
        for external in document.external_files(Some(pack), true) {
            if !files.contains_key(&external.address) {
                let bytes = fetch_address(&external.address).await?;
                files.insert(external.address, bytes);
            }
        }
        list.push((name.to_string(), pack.to_string(), document));
    }
    let ground = models::model_data_bytes("ground").await.map_err(|e| format!("The ground could not be read from the backend: {}", e.message()))?;
    *sources().models.borrow_mut() = Some(SceneModelBytes { models: list, files: Rc::new(files), ground: Rc::new(ground) });
    Ok(())
}
```

**Watch for.** Every failure becomes a sentence that names the file, so the
page's loading step can show it instead of a blank canvas.

**See also.** "Fetch every resource from the backend once before the first
scene", which calls it; "Fetch a glTF model and every file it names through
the generated client" for the same loader in the graphics frontend, with the
page cache; AGENT-README.txt, LOADING glTF MODELS.

### Fetch SVG documents from the backend once and keep them for every scene

**Also seen in.** lottie_files.rs (the same arrangement for Lottie files); main.rs (the start-up sequence that calls it)

**When you want this.** Several scenes draw SVG documents that live as files on
the backend. They should be fetched once, before the first scene is made, and
every scene should load from the kept text - with the same font bytes the page
registered for its own text, because SVG `<text>` is laid out from font BYTES,
not from the `FontRegistry`.

**The shape.** A small module keeps two thread-local lists: the font bytes
(pushed by the page's font loader as each font arrives) and the documents (name
and text). `fetch_svg_documents` calls the generated `..._svg_bytes` client
functions, one per document, and checks each is UTF-8. A scene calls
`load_svg(name)`, which parses the kept text into a shared `DrawingSvg` with
`DrawingSvgOptions { fonts, .. }`.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/svg_files.rs
use std::cell::RefCell;
use std::sync::Arc;

use codebrix_webgpu_animation::svg::{DrawingSvg, DrawingSvgOptions};

use crate::generated::api::svg_documents;

thread_local! {
    static FONTS: RefCell<Vec<Arc<Vec<u8>>>> = const { RefCell::new(Vec::new()) };
    static DOCUMENTS: RefCell<Vec<(&'static str, String)>> = const { RefCell::new(Vec::new()) };
}

/// Keeps a font's bytes for the SVG documents' text (Roboto first: it is the family used for
/// text whose family the fonts do not have).
pub fn set_svg_font(bytes: Vec<u8>) {
    FONTS.with(|f| f.borrow_mut().push(Arc::new(bytes)));
}

fn keep(name: &'static str, bytes: Vec<u8>) -> Result<(), String> {
    let text = String::from_utf8(bytes).map_err(|_| format!("The SVG document '{name}' from the backend is not UTF-8 text."))?;
    DOCUMENTS.with(|d| d.borrow_mut().push((name, text)));
    Ok(())
}

/// Fetches the SVG documents from the backend once (the generated `_bytes` calls).
pub async fn fetch_svg_documents() -> Result<(), String> {
    let failed = |name: &str, message: String| format!("The SVG document '{name}' could not be read from the backend: {message}");
    keep("gear-train", svg_documents::gear_train_svg_bytes().await.map_err(|e| failed("gear-train", e.message().to_string()))?)?;
    keep("clock", svg_documents::clock_svg_bytes().await.map_err(|e| failed("clock", e.message().to_string()))?)?;
    keep("smil-scene", svg_documents::smil_scene_svg_bytes().await.map_err(|e| failed("smil-scene", e.message().to_string()))?)?;
    keep("css-scene", svg_documents::css_scene_svg_bytes().await.map_err(|e| failed("css-scene", e.message().to_string()))?)?;
    keep("features", svg_documents::features_svg_bytes().await.map_err(|e| failed("features", e.message().to_string()))?)?;
    Ok(())
}

/// A fetched document loaded with the fonts (an empty document when it was not fetched - the
/// scene then shows the load error in its report).
pub fn load_svg(name: &str) -> Result<Arc<DrawingSvg>, String> {
    let text = DOCUMENTS.with(|d| d.borrow().iter().find(|(n, _)| *n == name).map(|(_, t)| t.clone())).unwrap_or_default();
    let fonts = FONTS.with(|f| f.borrow().clone());
    DrawingSvg::from_svg(&text, &DrawingSvgOptions { fonts, ..DrawingSvgOptions::default() }).map(Arc::new)
}
```

The page's loader feeds the same bytes to both places as each font arrives:

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
    for (file, family) in FONT_FILES {
        let bytes = fonts::font_file_bytes(file).await.map_err(|e| format!("The font {family} ({file}) could not be read from the backend: {}", e.message()))?;
        set_svg_font(bytes.clone());
        registry.register_font(bytes, None)?;
    }
```

**Watch for.**
- The crate never reads a file or fetches a URL; where the SVG text comes from
  is the application's choice. Here every resource comes from the backend
  through the generated client.
- The order of the font list matters: a family the document asks for that the
  fonts lack is drawn in `DrawingSvgOptions::font_family`, which defaults to
  the first font's family (and is reported). Push the default font first.
- Without any fonts, SVG text is reported and not drawn.
- A thread-local store is enough in a WebAssembly frontend, which runs on one
  thread; the scenes are made after the fetch completes, so `load_svg` never
  races it.

**See also.** "Fetch every resource from the backend once before the first
scene"; "Register fonts from backend bytes in one FontRegistry" in
BLUEPRINTS-Animation-SessionsLayersAndTime.md.

### Read Lottie files served by the backend once and keep them by name

**Also seen in.** svg_files.rs (the same arrangement for SVG text); main.rs (the start-up sequence)

**When you want this.** Lottie animations live on the backend as JSON files.
Reading one runs the crate's own pass over the JSON and then velato's import;
the sample does it once, at page load, never in a frame, and several scenes
then place the same document.

**The shape.** The page's loader fetches each file with its generated
`..._json_bytes` call and hands the bytes to `set_backend_lottie`, which reads
them with `DrawingLottie::load` and keeps the `Arc<DrawingLottie>` in a
thread-local map by name. A scene asks `backend_lottie(name)` for it. A file
that cannot be read stops the page with a message naming the file.

**Code.**

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/demo/lottie_files.rs
thread_local! {
    static BACKEND_LOTTIE: RefCell<HashMap<&'static str, Arc<DrawingLottie>>> = RefCell::new(HashMap::new());
}

/// Reads a Lottie file the backend served and keeps it, by name, for the Lottie scenes. The
/// error says what is wrong with the file.
pub fn set_backend_lottie(name: &'static str, json: &[u8]) -> Result<(), String> {
    let lottie = DrawingLottie::load(json, &DrawingLottieOptions::default()).map_err(|e| format!("The Lottie file {name} from the backend could not be read: {e}"))?;
    BACKEND_LOTTIE.with(|l| l.borrow_mut().insert(name, Arc::new(lottie)));
    Ok(())
}

/// A Lottie file the backend served (the page fetched every one before the scenes are made).
pub fn backend_lottie(name: &str) -> Option<Arc<DrawingLottie>> {
    BACKEND_LOTTIE.with(|l| l.borrow().get(name).cloned())
}
```

```rust
// From CodeBrix.WebPlatform.WebGpu/samples/GraphicsDemo/frontends/animation/src/main.rs
    // The Lottie scenes' animations (Lottie JSON) - resources of the backend too, read once here.
    let read = |e: codebrix_webplatform::api::ApiError| format!("A Lottie file could not be read from the backend: {}", e.message());
    set_backend_lottie("A_many_shapes.json", &lottie::many_shapes_json_bytes().await.map_err(read)?)?;
    set_backend_lottie("B_painterly.json", &lottie::painterly_json_bytes().await.map_err(read)?)?;
    set_backend_lottie("C_busy_scene.json", &lottie::busy_scene_json_bytes().await.map_err(read)?)?;
    set_backend_lottie("D_features.json", &lottie::features_json_bytes().await.map_err(read)?)?;
    set_backend_lottie("E_image_layer.json", &lottie::image_layer_json_bytes().await.map_err(read)?)?;
```

**Watch for.**
- The crate reads no files and fetches nothing; the bytes are the
  application's to supply.
- dotLottie archives (`.lottie`, a zip) are not read: `DrawingLottie::load`
  refuses them with an error that says so. Unpack them on the backend and serve
  the animation JSON (and its images as decoded pixels).
- The crate's own pass over the JSON runs before velato reads it. Content
  that would stop velato (a panic in its importer, or a whole file refused for
  one text layer, unknown layer type or unknown shape item) is turned into
  what velato reads, or removed; content with a plain exact answer is fixed
  (hidden shape items and masks of mode "none" removed, solid-colour layers
  made rectangles); a precomposition that holds itself is drawn once on each
  path into it instead of without end. Every change, and whatever is not
  drawn or drawn approximately, is listed by `DrawingLottie::report()`.
- A document that is not a Lottie animation, or is damaged (no frame rate,
  an out point not after its in point), is still refused with an error, and
  the sample stops the page with it.
