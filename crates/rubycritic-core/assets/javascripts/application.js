prettyPrint();

// sidebar navigation
$(function() {
  var loc = window.location.href; // returns the full URL
  if(/overview/.test(loc)) {
    $('.overview-nav').addClass('active');
  }
  else if(/code_index/.test(loc)) {
    $('.code-index-nav').addClass('active');
  }
  else if(/smells_index/.test(loc)) {
    $('.smells-index-nav').addClass('active');
  }
  else if(/simple_cov_index/.test(loc)) {
    $('.coverage-index-nav').addClass('active');
  }
});

var turbulenceData = turbulenceData || [];
var COLOR = {
  'A' : '#00B50E',
  'B': '#53D700',
  'C': '#FDF400',
  'D': '#FF6C00',
  'F': '#C40009'
};
var RATINGS = ['A', 'B', 'C', 'D', 'F'];
var CHART_HEIGHT = 400;
var SVG_NS = 'http://www.w3.org/2000/svg';

$(function() {
  drawChartWhenPresent('churn-vs-complexity-graph-container', drawChurnVsComplexity);
  drawChartWhenPresent('gpa-chart', drawGpaChart);
});

// Draws the chart in the element with the given id, when the page has it,
// and draws it again at the new width when the window is resized.
function drawChartWhenPresent(id, draw) {
  var container = document.getElementById(id);
  if (!container) {
    return;
  }
  draw(container);
  var resizeTimer;
  $(window).on('resize', function() {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(function() { draw(container); }, 100);
  });
}

function svgElement(name, attributes, parent) {
  var element = document.createElementNS(SVG_NS, name);
  for (var attribute in attributes) {
    element.setAttribute(attribute, attributes[attribute]);
  }
  if (parent) {
    parent.appendChild(element);
  }
  return element;
}

function svgText(text, attributes, parent) {
  var element = svgElement('text', attributes, parent);
  element.textContent = text;
  return element;
}

// Empties the container and gives it an SVG of its width and a tooltip.
function newChart(container) {
  $(container).empty().css('position', 'relative');
  var width = container.clientWidth;
  var svg = svgElement('svg', {
    width: width,
    height: CHART_HEIGHT,
    'class': 'chart',
    role: 'img'
  }, container);
  var tooltip = $('<div class="chart-tooltip"></div>').hide().appendTo(container);
  return { svg: svg, width: width, tooltip: tooltip };
}

function showTooltip(chart, html, x, y) {
  chart.tooltip.html(html).show();
  var left = Math.min(Math.max(x - chart.tooltip.outerWidth() / 2, 0), chart.width - chart.tooltip.outerWidth());
  chart.tooltip.css({ left: left, top: y - chart.tooltip.outerHeight() - 12 });
}

function escapeHtml(text) {
  return $('<div>').text(text).html();
}

// A round step for about five ticks from 0 to max, and the last tick. With
// wholeSteps, the step is at least 1.
function axisTicks(max, wholeSteps) {
  if (max <= 0) {
    return { step: 1, max: 1 };
  }
  var rough = max / 5;
  var magnitude = Math.pow(10, Math.floor(Math.log(rough) / Math.LN10));
  var step = [1, 2, 2.5, 5, 10].map(function(factor) { return factor * magnitude; })
    .filter(function(candidate) { return candidate >= rough && (!wholeSteps || candidate % 1 === 0); })[0];
  return { step: step, max: Math.ceil(max / step) * step };
}

function tickLabel(value) {
  return parseFloat(value.toPrecision(12)).toString();
}

function drawChurnVsComplexity(container) {
  var chart = newChart(container);
  var svg = chart.svg;
  var margin = { top: 50, right: 20, bottom: 55, left: 65 };
  var plotWidth = chart.width - margin.left - margin.right;
  var plotHeight = CHART_HEIGHT - margin.top - margin.bottom;
  // Churn is a number of commits.
  var xTicks = axisTicks(Math.max.apply(null, turbulenceData.map(function(data) { return data.x; }).concat(0)), true);
  var yTicks = axisTicks(Math.max.apply(null, turbulenceData.map(function(data) { return data.y; }).concat(0)));
  var xPosition = function(x) { return margin.left + x / xTicks.max * plotWidth; };
  var yPosition = function(y) { return margin.top + plotHeight - y / yTicks.max * plotHeight; };

  svgText('Churn vs Complexity', { x: chart.width / 2, y: 25, 'class': 'chart-title' }, svg);

  for (var y = 0; y <= yTicks.max + yTicks.step / 2; y += yTicks.step) {
    svgElement('line', { x1: margin.left, x2: margin.left + plotWidth, y1: yPosition(y), y2: yPosition(y), 'class': 'chart-grid' }, svg);
    svgText(tickLabel(y), { x: margin.left - 8, y: yPosition(y) + 4, 'class': 'chart-tick chart-tick-y' }, svg);
  }
  for (var x = 0; x <= xTicks.max + xTicks.step / 2; x += xTicks.step) {
    svgElement('line', { x1: xPosition(x), x2: xPosition(x), y1: margin.top + plotHeight, y2: margin.top + plotHeight + 6, 'class': 'chart-axis' }, svg);
    svgText(tickLabel(x), { x: xPosition(x), y: margin.top + plotHeight + 20, 'class': 'chart-tick chart-tick-x' }, svg);
  }
  svgElement('line', { x1: margin.left, x2: margin.left + plotWidth, y1: margin.top + plotHeight, y2: margin.top + plotHeight, 'class': 'chart-axis' }, svg);
  svgText('Churn', { x: margin.left + plotWidth / 2, y: CHART_HEIGHT - 10, 'class': 'chart-axis-title' }, svg);
  svgText('Complexity', {
    x: 0, y: 0, 'class': 'chart-axis-title',
    transform: 'translate(18,' + (margin.top + plotHeight / 2) + ') rotate(-90)'
  }, svg);

  turbulenceData.forEach(function(data) {
    var point = svgElement('circle', {
      cx: xPosition(data.x), cy: yPosition(data.y), r: 5,
      fill: COLOR[data.rating] || 'steelblue', 'class': 'chart-point'
    }, svg);
    $(point).on('mouseenter', function() {
      showTooltip(chart, '<b>' + escapeHtml(data.name) + '</b><br>Committed ' + data.x +
        ' times, with Flog score of ' + data.y, xPosition(data.x), yPosition(data.y));
    }).on('mouseleave', function() { chart.tooltip.hide(); });
  });
}

function drawGpaChart(container) {
  var chart = newChart(container);
  var svg = chart.svg;
  var legendHeight = 40;
  var centerX = chart.width / 2;
  var centerY = (CHART_HEIGHT - legendHeight) / 2;
  var outerRadius = Math.min(chart.width, CHART_HEIGHT - legendHeight) * 0.9 / 2;
  var innerRadius = outerRadius * 0.65;
  var slices = getGpaData();
  var start = -Math.PI / 2;

  if (slices.every(function(slice) { return !(slice.y > 0); })) {
    svgElement('circle', {
      cx: centerX, cy: centerY, r: (outerRadius + innerRadius) / 2,
      'stroke-width': outerRadius - innerRadius, 'class': 'chart-empty-ring'
    }, svg);
  }
  slices.forEach(function(slice) {
    if (!(slice.y > 0)) {
      return;
    }
    var end = start + slice.y / 100 * 2 * Math.PI;
    var arc = svgElement('path', {
      d: donutSlice(centerX, centerY, outerRadius, innerRadius, start, Math.min(end, start + 2 * Math.PI - 1e-6)),
      fill: slice.color, 'class': 'chart-slice'
    }, svg);
    var middle = (start + end) / 2;
    $(arc).on('mouseenter', function() {
      showTooltip(chart, '<b>' + slice.name + '</b>: ' + slice.y + ' %',
        centerX + Math.cos(middle) * outerRadius, centerY + Math.sin(middle) * outerRadius);
    }).on('mouseleave', function() { chart.tooltip.hide(); });
    start = end;
  });

  var itemWidth = 50;
  var legendX = centerX - slices.length * itemWidth / 2;
  slices.forEach(function(slice, index) {
    var x = legendX + index * itemWidth;
    svgElement('circle', { cx: x + 8, cy: CHART_HEIGHT - legendHeight / 2, r: 6, fill: slice.color }, svg);
    svgText(slice.name, { x: x + 20, y: CHART_HEIGHT - legendHeight / 2 + 5, 'class': 'chart-legend' }, svg);
  });

  $('<div class="chart-center-label"></div>')
    .html('<span class="obtained-score">' + score.toFixed(2) + '</span><span class="total-score">/100</span>')
    .css({ top: centerY, left: centerX })
    .appendTo(container);
}

// The SVG path of the ring between the two radii, from angle start to end.
function donutSlice(centerX, centerY, outerRadius, innerRadius, start, end) {
  var largeArc = end - start > Math.PI ? 1 : 0;
  var point = function(radius, angle) {
    return (centerX + Math.cos(angle) * radius) + ' ' + (centerY + Math.sin(angle) * radius);
  };
  return 'M ' + point(outerRadius, start) +
    ' A ' + outerRadius + ' ' + outerRadius + ' 0 ' + largeArc + ' 1 ' + point(outerRadius, end) +
    ' L ' + point(innerRadius, end) +
    ' A ' + innerRadius + ' ' + innerRadius + ' 0 ' + largeArc + ' 0 ' + point(innerRadius, start) + ' Z';
}

function getGpaData(){
  var counts = RATINGS.map(getRatingWiseCount);
  var total = counts.reduce(function(sum, count) { return sum + count; }, 0);
  return RATINGS.map(function(rating, index) {
    return {name: rating, y: parseFloat(calculatePercentage(counts[index], total).toFixed(2)), color: COLOR[rating]};
  });
};

function calculatePercentage(gradeCount, total){
    return (gradeCount/total)*100;
};

function getRatingWiseCount(rating){
  var count = 0;
  turbulenceData.forEach(function(data, index){
    if(data.rating === rating){
      count++;
    }
  });
  return count;
};

function emphasizeLineFromFragment() {
  emphasizeLine(window.location.hash)
}

$(".js-file-code").on("click", ".js-smell-location", emphasizeLineFromHref);

function emphasizeLineFromHref(event) {
  if (hrefTargetIsOnCurrentPage(this) && !event.ctrlKey) {
    $(".js-file-code li").removeClass("highlight");
    var lineId = "#" + this.href.split("#")[1];
    emphasizeLine(lineId);
    return false;
  }
}

function hrefTargetIsOnCurrentPage(aTag) {
  return (window.location.pathname === aTag.pathname);
}

function emphasizeLine(lineReference) {
  scrollToTarget(lineReference);
  highlightLine(lineReference);
}

function scrollToTarget(lineReference) {
  window.location.hash = lineReference;
  $.scrollTo(lineReference, {
    duration: 300,
    easing: "linear",
    offset: {top: -87},
    axis: 'y'
  });
}

function highlightLine(lineReference) {
  $(lineReference).addClass("highlight");
}

$("#toggle-code").on("click", showCode);
$("#toggle-smells").on("click", showSmells);
$("#toggle-coverage").on("click", showCoverage);

function showCode() {
  $('#toggle-code').parent('li').addClass('active');
  $('#toggle-smells').parent('li').removeClass('active');
  $('#toggle-coverage').parent('li').removeClass('active');
  $(".smells").hide();
}

function showSmells() {
  $('#toggle-code').parent('li').removeClass('active');
  $('#toggle-coverage').parent('li').removeClass('active');
  $('#toggle-smells').parent('li').addClass('active');
  $(".smells").show();
}

function showCoverage() {
  $('#toggle-code').parent('li').removeClass('active');
  $('#toggle-smells').parent('li').removeClass('active');
  $('#toggle-coverage').parent('li').addClass('active');
  $(".coverage").show();
}

$("#codeTable")
  .tablesorter({          // Sort the table
    sortList: [[0,1]]
  });

$("#smellsTable")
  .tablesorter({          // Sort the table
    sortList: [[0,0]]
  });

$("#coverageTable")
  .tablesorter({          // Sort the table
    sortList: [[0,1]]
  });

$(".js-timeago").timeago();

$(function(){
  $('.table-header').click(function(){
    $('.table-header').not(this).each(function(){
      $(this).removeClass('active');
      $(this).find('.sort-type').removeClass('table-header-asc');
      $(this).find('.sort-type').removeClass('table-header-desc');
    });
    if($(this).hasClass('active')){
      $(this).find('.sort-type').toggleClass('table-header-asc table-header-desc');
    }
    else{
      $(this).addClass('active');
      $(this).find('.sort-type').addClass('table-header-asc');
    }
  });
});

function assignIdsToCodeLines(){
  $($('.linenums')[1]).children().each(function(index){
    $(this).attr('id', "L" + index)
  });
};

$(document).ready(function(){
  assignIdsToCodeLines();
  emphasizeLineFromFragment();
  initTableFilters();
});

var initTableFilters = function() {
  $("#codeTable").filterTable({ignoreColumns: [2], placeholder: 'Filter by Name'});
  $("#smellsTable").filterTable({ignoreColumns: [2, 3, 4, 5], placeholder: 'Filter by Smell or Location', inputSelector: 'form-control'});
  $("#coverageTable").filterTable({ignoreColumns: [0], placeholder: 'Filter by Smell or Location', inputSelector: 'form-control'});
}
