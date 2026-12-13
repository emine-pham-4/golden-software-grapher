<h1 align="center">Golden Software Grapher - 2D and 3D Scientific Graphing for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-44cc11?style=flat" alt="Version 2026"></p>

<p align="center"><i>Golden Software Grapher - scientific plotting, 2D graph types, 3D surface plots, Windows data workflow</i></p>

<p align="center"><img src="./assets/cover.png" alt="Golden Software Grapher on Windows, reference page banner" width="100%"></p>

<h2 align="center">Grab the Installer</h2>

<p align="center">
  <a href="https://emine-pham-4.github.io/golden-software-grapher/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Golden Software Grapher

Golden Software Grapher is a plotting and graphing application from Golden Software for scientists and engineers. It builds 2D and 3D graphs from worksheet data, with a Windows workflow covering data import, axis setup, plot styling, and export to image, PDF, or clipboard formats.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 16 GB |
| GPU | DirectX 11 capable | Dedicated GPU with 2 GB VRAM |
| Storage | 1 GB free space | 5 GB free space on SSD |
| Graph file size | Projects under 50 MB | 64-bit build for large worksheets and 3D scenes |

## Recipes
​
### Recipe 1: Import a CSV and build a first XY plot

Turn a delimited text file into a line or scatter graph.

1. Choose File > Import, set the file type to CSV or Delimited Text, and pick your file.
2. In the Import Options dialog, confirm the delimiter, header row, and column types.
3. Select the X and Y columns in the worksheet, then choose Graph > 2D XY Graphs > Line/Scatter.
4. Use the Plot Wizard to set line, symbol, and axis titles, then click Finish.

**Gotcha:** Text columns imported as Text type are excluded from the XY plot picker until retyped as Numeric in the worksheet.

### Recipe 2: Plot a third variable as symbol size or color

Map a Z column onto a scatter plot as a visual encoding.

1. Create the XY scatter plot from your X and Y columns.
2. Double-click the plot to open Plot Properties > Symbol tab.
3. Set Symbol size method to a worksheet column and choose your Z column.
4. On the Symbol color tab, set Fill color method to Colormap and assign the Z column.

**Gotcha:** Colormap ranges default to the full data range, so set Min and Max explicitly to keep scales consistent across multiple graphs.

### Recipe 3: Build a 3D surface from an XYZ grid

Render a surface from scattered or gridded XYZ data.

1. Select the X, Y, and Z columns in the worksheet.
2. Choose Graph > 3D Graphs > Surface, then confirm the grid method in the dialog.
3. Set the grid spacing and method (Kriging, Inverse Distance, or Nearest Neighbor).
4. In the 3D view, adjust rotation, tilt, and lighting in the Surface Properties dialog.

**Gotcha:** Irregularly spaced points require gridding first; Grapher will not draw a surface directly from raw scattered XYZ rows.

### Recipe 4: Add a second Y axis for mixed units

Overlay two series that use different scales on one graph.

1. Select the second data series and drag it onto the existing plot, or choose Graph > Add to Graph.
2. In Plot Properties > Axes, enable the right Y axis.
3. Assign the second plot to the right axis and set its scale and tick labels.
4. Adjust tick intervals on both Y axes so gridlines do not collide.

**Gotcha:** Gridlines from both Y axes draw independently, so disable gridlines on one axis or they will overlap and cross the plot.

### Recipe 5: Export a publication-quality figure
​
Produce a vector or high-DPI raster for a paper or report.

1. Choose File > Export/Print and pick the export format.
2. For vector output, select PDF, EPS, or SVG; for raster, set DPI to 300 or higher.
3. Set the page size and orientation to match your target layout.
4. Click OK and inspect the exported file for font substitution.

**Gotcha:** Symbol fonts and custom fonts may not embed in EPS; convert text to curves or switch to TrueType fonts before export.

### Recipe 6: Build a reusable graph template

Save a styled graph as a template for repeated production plots.

1. Style the finished graph fully, including axes, titles, legend, and colors.
2. Choose File > Save As and set the type to Graph Template (.grt).
3. For a new dataset, choose Graph > Create Graph from Template and select the saved file.
4. Verify that template object links still point to the intended page positions.

**Gotcha:** Templates store page positions, not data bindings; every new plot still needs its worksheet columns reassigned after applying the template.

## FAQ

### How do I switch a text column to numeric for plotting?

Right-click the column header in the worksheet, choose Column Type, and set it to Numeric. Grapher re-parses the values and the column becomes available in the XY and Z pickers.

### Can Grapher open files from Grapher versions released years ago?
​
Older GRF project files generally open, but newer objects may be added or renamed. Keep a copy of the original file before saving in the current format.

### What is the difference between a GRF file and a GRT template?

GRF files are full graph projects with their data and layout. GRT files hold only the styling and layout, meant to be applied to fresh data.

### How do I keep legend entries and axis titles consistent across many graphs?

Save the styled graph as a GRT template and apply it to each new plot. Reassign the data columns after applying, since templates carry layout rather than data links.

## Notes

Golden Software Grapher and the Grapher name are trademarks of Golden Software LLC. This page is informational and not an official Golden Software publication. Feature names, file formats, and dialog layouts vary by release, so confirm against the build you have installed.

<!-- m:7819573e2d -->

