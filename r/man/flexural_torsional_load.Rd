\name{flexural_torsional_load}
\alias{flexural_torsional_load}
\alias{flexural_torsional_load_f32}
\title{flexural torsional load}
\description{Calls the C function rm_stability_flexural_torsional_load. Use one consistent unit system for all inputs; angles are in radians. The result is an elastic value of mechanics, not a design strength.}
\usage{
flexural_torsional_load(px, py, pz, x0, y0, r0)
flexural_torsional_load_f32(px, py, pz, x0, y0, r0)
}
\arguments{
\item{px}{numeric, one number.}
\item{py}{numeric, one number.}
\item{pz}{numeric, one number.}
\item{x0}{numeric, one number.}
\item{y0}{numeric, one number.}
\item{r0}{numeric, one number.}
}
\value{A number. An error of class \code{ricemath_stability_error} is signalled for input the library rejects.}
