use leptos::prelude::*;

#[component]
fn App() -> impl IntoView {
    view! {
        <header class="site-header">
            <div class="container nav-wrap">
                <a class="brand" href="#" aria-label="India Cyber Cafe home">
                    <span class="brand-mark"><span>"i"</span><b>"c"</b></span>
                    <span class="brand-name">"india cyber cafe"<small>"DIGITAL SERVICES"</small></span>
                </a>
                <nav class="desktop-nav" aria-label="Main navigation">
                    <a href="#services">"Services"</a>
                    <a href="#about">"Why ICC"</a>
                    <a href="#process">"How it works"</a>
                </nav>
                <a class="nav-cta" href="https://indiacybercafe.com/">"Visit ICC" <span>"↗"</span></a>
            </div>
        </header>

        <main>
            <section class="hero">
                <div class="hero-orb orb-one"></div><div class="hero-orb orb-two"></div>
                <div class="container hero-grid">
                    <div class="hero-copy">
                        <div class="eyebrow"><span class="eyebrow-dot"></span>"YOUR EVERYDAY DIGITAL PARTNER"</div>
                        <h1>"Your work, "<em>"made"</em><br/>"wonderfully "<em>"simple."</em></h1>
                        <p class="hero-lead">"From online applications to document services, get the digital assistance you need — all in one place."</p>
                        <div class="hero-actions">
                            <a class="button button-primary" href="https://indiacybercafe.com/">"Explore services" <span>"↗"</span></a>
                            <a class="text-link" href="#about">"Get to know us" <span>"→"</span></a>
                        </div>
                        <div class="hero-note"><span class="note-check">"✓"</span>"Simple process" <i></i> "Helpful support" <i></i> "Digital convenience"</div>
                    </div>
                    <div class="hero-art" aria-label="Illustration of digital services dashboard">
                        <div class="art-glow"></div>
                        <div class="orbit orbit-a"></div><div class="orbit orbit-b"></div>
                        <div class="dashboard-card">
                            <div class="dash-top"><div class="dash-brand"><span class="mini-mark">"i"</span><b>"ICC"</b></div><span class="live-pill"><i></i>" DIGITAL DESK"</span></div>
                            <div class="dash-heading">"What can we help you with?"</div>
                            <div class="dash-sub">"Your services, neatly organised."</div>
                            <div class="dash-grid">
                                <div class="dash-tile tile-orange"><span class="tile-icon">"▤"</span><b>"Online forms"</b><small>"Applications & registrations"</small></div>
                                <div class="dash-tile tile-blue"><span class="tile-icon">"▧"</span><b>"Documents"</b><small>"PDF & document support"</small></div>
                                <div class="dash-tile tile-green"><span class="tile-icon">"▣"</span><b>"Print & scan"</b><small>"Everyday document needs"</small></div>
                                <div class="dash-tile tile-purple"><span class="tile-icon">"⌘"</span><b>"Digital help"</b><small>"Guidance when you need it"</small></div>
                            </div>
                            <div class="dash-bottom"><span class="dash-avatar">"i"</span><span><b>"India Cyber Cafe"</b><small>"Making digital easier"</small></span><span class="dash-arrow">"↗"</span></div>
                        </div>
                        <div class="float-card float-top"><span class="float-icon">"✓"</span><span><b>"One simple place"</b><small>"For everyday digital tasks"</small></span></div>
                        <div class="float-card float-bottom"><span class="float-spark">"✳"</span><span><b>"Less hassle"</b><small>"More time for what matters"</small></span></div>
                    </div>
                </div>
                <div class="container hero-bottom"><span>"A BETTER WAY TO GET THINGS DONE"</span><div class="bottom-line"></div><span>"WELCOME TO ICC"</span></div>
            </section>

            <section class="services section-pad" id="services">
                <div class="container">
                    <div class="section-head">
                        <div><div class="eyebrow"><span class="eyebrow-dot"></span>"WHAT WE DO"</div><h2>"Digital services for "<em>"real life."</em></h2></div>
                        <p>"The everyday tasks that matter, brought together with clear guidance and a simpler experience."</p>
                    </div>
                    <div class="service-grid">
                        <article class="service-card"><div class="service-icon icon-orange">"01"</div><div class="service-meta">"APPLICATIONS"</div><h3>"Online forms & applications"</h3><p>"Get help navigating online forms, registrations and application processes."</p><a href="https://indiacybercafe.com/" aria-label="Explore online application services">"Explore service" <span>"→"</span></a></article>
                        <article class="service-card"><div class="service-icon icon-blue">"02"</div><div class="service-meta">"DOCUMENTS"</div><h3>"Document assistance"</h3><p>"Practical support for document preparation, PDF tasks and digital files."</p><a href="https://indiacybercafe.com/" aria-label="Explore document services">"Explore service" <span>"→"</span></a></article>
                        <article class="service-card"><div class="service-icon icon-green">"03"</div><div class="service-meta">"PRINT & SCAN"</div><h3>"Printing & scanning"</h3><p>"Get your important paperwork ready with convenient print and scan services."</p><a href="https://indiacybercafe.com/" aria-label="Explore printing services">"Explore service" <span>"→"</span></a></article>
                        <article class="service-card"><div class="service-icon icon-purple">"04"</div><div class="service-meta">"DIGITAL TOOLS"</div><h3>"Useful online tools"</h3><p>"Make common digital tasks easier with handy tools and guided workflows."</p><a href="https://indiacybercafe.com/" aria-label="Explore digital tools">"Explore service" <span>"→"</span></a></article>
                        <article class="service-card"><div class="service-icon icon-yellow">"05"</div><div class="service-meta">"ID SERVICES"</div><h3>"Identity-related services"</h3><p>"Find assistance for eligible identity-document application and update processes."</p><a href="https://indiacybercafe.com/" aria-label="Explore identity services">"Explore service" <span>"→"</span></a></article>
                        <article class="service-card service-feature"><div class="service-icon icon-dark">"06"</div><div class="service-meta">"PERSONAL SUPPORT"</div><h3>"A little help goes a long way"</h3><p>"Not sure where to start? Explore the platform and find the right next step."</p><a href="https://indiacybercafe.com/">"Visit India Cyber Cafe" <span>"↗"</span></a></article>
                    </div>
                </div>
            </section>

            <section class="about section-pad" id="about">
                <div class="container about-grid">
                    <div class="about-visual">
                        <div class="about-panel">
                            <div class="panel-label">"THE ICC APPROACH"</div>
                            <div class="big-quote">"Technology should feel like a helping hand, not another hurdle."</div>
                            <div class="quote-rule"></div>
                            <div class="panel-foot"><span class="panel-stamp">"ICC"</span><span>"Simple. Useful. Accessible."</span></div>
                        </div>
                        <div class="about-decoration dec-one"></div><div class="about-decoration dec-two"></div>
                    </div>
                    <div class="about-copy">
                        <div class="eyebrow"><span class="eyebrow-dot"></span>"WHY INDIA CYBER CAFE"</div>
                        <h2>"Digital made "<em>"human."</em></h2>
                        <p>"The online world can be complicated. We believe getting everyday digital work done should feel clear, approachable and convenient."</p>
                        <div class="value-list">
                            <div class="value-item"><span class="value-number">"01"</span><div><b>"Clarity at every step"</b><p>"Straightforward information helps you understand what to do next."</p></div></div>
                            <div class="value-item"><span class="value-number">"02"</span><div><b>"Services in one place"</b><p>"Explore useful digital services without jumping between multiple starting points."</p></div></div>
                            <div class="value-item"><span class="value-number">"03"</span><div><b>"People-first assistance"</b><p>"A practical, helpful approach for the digital tasks in your day."</p></div></div>
                        </div>
                        <a class="button button-dark" href="https://indiacybercafe.com/">"Discover ICC" <span>"↗"</span></a>
                    </div>
                </div>
            </section>

            <section class="process section-pad" id="process">
                <div class="container">
                    <div class="process-heading"><div class="eyebrow"><span class="eyebrow-dot"></span>"GETTING STARTED"</div><h2>"Three steps. "<em>"One easier day."</em></h2><p>"A simple path from finding a service to taking your next step."</p></div>
                    <div class="steps">
                        <div class="step"><span class="step-no">"01"</span><div class="step-icon">"⌕"</div><h3>"Find your service"</h3><p>"Browse the available services and choose what matches your need."</p></div>
                        <div class="step-connector"></div>
                        <div class="step"><span class="step-no">"02"</span><div class="step-icon">"▤"</div><h3>"Follow the guidance"</h3><p>"Review the details and understand the documents or information required."</p></div>
                        <div class="step-connector"></div>
                        <div class="step"><span class="step-no">"03"</span><div class="step-icon">"↗"</div><h3>"Take the next step"</h3><p>"Continue to the relevant ICC service and move forward with confidence."</p></div>
                    </div>
                </div>
            </section>

            <section class="final-cta">
                <div class="container cta-inner">
                    <div class="cta-orb"></div><div class="cta-copy"><div class="eyebrow eyebrow-light"><span class="eyebrow-dot"></span>"READY WHEN YOU ARE"</div><h2>"Let's make digital "<em>"simple."</em></h2><p>"Your next digital task deserves a smoother start. Explore India Cyber Cafe today."</p></div>
                    <a class="button button-white" href="https://indiacybercafe.com/">"Visit India Cyber Cafe" <span>"↗"</span></a>
                </div>
            </section>
        </main>

        <footer class="site-footer">
            <div class="container footer-main">
                <a class="brand footer-brand" href="#"><span class="brand-mark"><span>i</span><b>c</b></span><span class="brand-name">"india cyber cafe"<small>"DIGITAL SERVICES"</small></span></a>
                <p>"Making everyday digital services simpler."</p>
                <a class="footer-link" href="https://indiacybercafe.com/">"indiacybercafe.com" <span>"↗"</span></a>
            </div>
            <div class="container footer-bottom"><span>"© 2026 India Cyber Cafe. All rights reserved."</span><span>"Built for a simpler digital experience."</span></div>
        </footer>
    }
}

fn main() {
    mount_to_body(App);
}
